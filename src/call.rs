//! One call: its end, and for a search the progress before it.

use std::collections::VecDeque;
use std::fmt;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use serde_json::Value;

use crate::check::{FromEngine, Misfit};
use crate::error::Error;
use crate::types::{ProgressParams, SearchResult};

/// How much progress of a search waits at most for a program that does not take it: messages, and
/// the bytes of their lines.
const MOST_PROGRESS: usize = 256;
const MOST_PROGRESS_BYTES: usize = 16 << 20;

pub(crate) struct Call<T> {
    state: Mutex<State<T>>,
    changed: Condvar,
}

struct State<T> {
    outcome: Option<Result<T, Error>>,
    /// Each with the length of its line.
    progress: VecDeque<(ProgressParams, usize)>,
    progress_bytes: usize,
}

impl<T> State<T> {
    fn take_progress(&mut self) -> Option<ProgressParams> {
        let (progress, bytes) = self.progress.pop_front()?;
        self.progress_bytes -= bytes;
        Some(progress)
    }
}

impl<T: Clone> Call<T> {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State {
                outcome: None,
                progress: VecDeque::new(),
                progress_bytes: 0,
            }),
            changed: Condvar::new(),
        })
    }

    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().expect("nothing panics in here")
    }

    /// Ends the call. `false` if it has ended already; then nothing changes.
    pub(crate) fn finish(&self, outcome: Result<T, Error>) -> bool {
        let mut state = self.lock();
        let open = state.outcome.is_none();
        if open {
            state.outcome = Some(outcome);
            self.changed.notify_all();
        }
        open
    }

    pub(crate) fn is_finished(&self) -> bool {
        self.lock().outcome.is_some()
    }

    pub(crate) fn wait(&self) -> Result<T, Error> {
        let mut state = self.lock();
        loop {
            if let Some(outcome) = &state.outcome {
                return outcome.clone();
            }
            state = self.changed.wait(state).expect("nothing panics in here");
        }
    }

    /// `None` if the call is still open after this time.
    pub(crate) fn wait_timeout(&self, limit: Duration) -> Option<Result<T, Error>> {
        let (state, _) = self
            .changed
            .wait_timeout_while(self.lock(), limit, |state| state.outcome.is_none())
            .expect("nothing panics in here");
        state.outcome.clone()
    }

    /// Adds progress, unless the call has ended. If too much waits, the oldest goes.
    pub(crate) fn add_progress(&self, progress: ProgressParams, bytes: usize) {
        let mut state = self.lock();
        if state.outcome.is_some() {
            return;
        }
        state.progress_bytes += bytes;
        while (state.progress.len() >= MOST_PROGRESS || state.progress_bytes > MOST_PROGRESS_BYTES)
            && state.take_progress().is_some()
        {}
        state.progress.push_back((progress, bytes));
        self.changed.notify_all();
    }

    /// Waits for the next progress. `None` if there will be none.
    fn next_progress(&self) -> Option<ProgressParams> {
        let mut state = self.lock();
        loop {
            if let Some(progress) = state.take_progress() {
                return Some(progress);
            }
            if state.outcome.is_some() {
                return None;
            }
            state = self.changed.wait(state).expect("nothing panics in here");
        }
    }
}

/// A call of any type, as the session sees it.
pub(crate) trait AnyCall: Send + Sync {
    /// Ends the call with this result, if it fits.
    fn answer(&self, result: Value) -> Result<(), Misfit>;
    fn fail(&self, error: Error);
    fn add_progress(&self, progress: ProgressParams, bytes: usize);
}

impl<T: FromEngine + Clone + Send> AnyCall for Call<T> {
    fn answer(&self, result: Value) -> Result<(), Misfit> {
        self.finish(Ok(T::read(result)?));
        Ok(())
    }

    fn fail(&self, error: Error) {
        self.finish(Err(error));
    }

    fn add_progress(&self, progress: ProgressParams, bytes: usize) {
        self.add_progress(progress, bytes);
    }
}

/// The answer to a call that has been sent.
///
/// The call goes on if this is dropped; nobody hears of its answer then.
#[must_use = "the engine may have refused, and nobody would know"]
pub struct Pending<T>(Arc<Call<T>>);

impl<T: Clone> Pending<T> {
    pub(crate) fn new(call: Arc<Call<T>>) -> Self {
        Self(call)
    }

    /// Waits for the answer.
    ///
    /// # Errors
    ///
    /// What the engine answered, or how the session ended.
    pub fn wait(&self) -> Result<T, Error> {
        self.0.wait()
    }

    /// Waits for the answer until this time limit, counted from now and not from the call.
    ///
    /// # Errors
    ///
    /// As [`wait`](Self::wait), and [`Error::Timeout`] if the limit passes. That ends the call:
    /// an answer that still comes is dropped. The session goes on.
    pub fn wait_timeout(&self, limit: Duration) -> Result<T, Error> {
        self.0.wait_timeout(limit).unwrap_or_else(|| {
            self.0.finish(Err(Error::Timeout));
            self.0.wait()
        })
    }

    /// Whether [`wait`](Self::wait) would return at once.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }
}

impl<T> fmt::Debug for Pending<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pending").finish_non_exhaustive()
    }
}

/// The progress of a search in the order in which it was sent: an iterator that waits for the
/// next, and ends with the search.
///
/// A program that takes it more slowly than it comes misses some of it, but never the newest.
/// Two of the same search share what comes; each message goes to one of them.
///
/// It can be sent to another thread, so that the search can have a time limit meanwhile: with
/// [`Search::wait_timeout`](crate::Search::wait_timeout) here and the loop there.
pub struct Progress(Arc<Call<SearchResult>>);

impl Progress {
    pub(crate) fn new(call: Arc<Call<SearchResult>>) -> Self {
        Self(call)
    }
}

impl Iterator for Progress {
    type Item = ProgressParams;

    fn next(&mut self) -> Option<ProgressParams> {
        self.0.next_progress()
    }
}

impl fmt::Debug for Progress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Progress").finish_non_exhaustive()
    }
}
