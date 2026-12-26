use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use crate::call::{Call, Pending, Progress};
use crate::connection::Connection;
use crate::error::Error;
use crate::generated::{Id, PonderHitParams, StopParams};
use crate::types::{Clock, SearchParams, SearchResult, StopResult};

/// A search that the engine runs.
///
/// Waiting takes it by reference, so that another thread can stop it meanwhile. Dropping it while
/// it runs stops it, and throws its result away.
pub struct Search {
    connection: Arc<Connection>,
    id: i64,
    call: Arc<Call<SearchResult>>,
}

impl Search {
    pub(crate) fn start(connection: Arc<Connection>, params: &SearchParams) -> Self {
        let (id, call) = connection.request("search", params);
        Self {
            connection,
            id,
            call,
        }
    }

    /// The progress from now on, and what has come and nobody has taken.
    #[must_use]
    pub fn progress(&self) -> Progress {
        Progress::new(Arc::clone(&self.call))
    }

    /// Waits for the result.
    ///
    /// # Errors
    ///
    /// What the engine answered, or how the session ended. After [`discard`](Self::discard) the
    /// engine answers with [`ErrorKind::Cancelled`](crate::types::ErrorKind::Cancelled).
    pub fn wait(&self) -> Result<SearchResult, Error> {
        self.call.wait()
    }

    /// Waits for the result until this time limit, counted from now and not from the call.
    ///
    /// # Errors
    ///
    /// As [`wait`](Self::wait), and [`Error::Timeout`] if the limit passes. That ends the search:
    /// it is stopped, and what still comes of it is dropped. The session goes on.
    pub fn wait_timeout(&self, limit: Duration) -> Result<SearchResult, Error> {
        self.call.wait_timeout(limit).unwrap_or_else(|| {
            self.give_up();
            self.call.wait()
        })
    }

    /// Whether [`wait`](Self::wait) would return at once.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.call.is_finished()
    }

    /// Stops the search. It ends with its result, the best move so far.
    ///
    /// The answer says whether there was a search to stop: it may have just ended.
    pub fn stop(&self) -> Pending<StopResult> {
        self.send_stop(None)
    }

    /// Stops the search and throws its result away: `stop` with `discard`.
    pub fn discard(&self) -> Pending<StopResult> {
        self.send_stop(Some(true))
    }

    /// Tells a search with `ponder` that the expected move was played. The limits count from here;
    /// the new clocks are needed if they have clocks.
    pub fn ponder_hit(&self, clock: Option<Clock>) -> Pending<()> {
        let search = Id::Integer(self.id);
        let params = PonderHitParams { search, clock };
        let (_, call) = self.connection.request("ponderHit", &params);
        Pending::new(call)
    }

    fn send_stop(&self, discard: Option<bool>) -> Pending<StopResult> {
        let search = Id::Integer(self.id);
        let params = StopParams { search, discard };
        let (_, call) = self.connection.request("stop", &params);
        Pending::new(call)
    }

    /// Ends the call, if it is open, and the search with it.
    fn give_up(&self) {
        if self.call.finish(Err(Error::Timeout)) {
            let _ = self.discard();
        }
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        self.give_up();
    }
}

impl fmt::Debug for Search {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Search")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}
