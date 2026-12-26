//! The messages of a session, and the threads that carry them.
//!
//! One thread reads what the engine says, one writes to it, one copies its standard error, and
//! one sees to its end. None of them waits for another, or for the program.

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::panic::{self, AssertUnwindSafe};
use std::process::{Child, ExitStatus};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Map, Value};

use crate::call::{AnyCall, Call};
use crate::check::{FromEngine, Misfit, check_params};
use crate::error::Error;
use crate::types::{EngineError, ProgressParams};

/// The longest message, without the end of its line.
const MOST_BYTES: usize = 1 << 20;

/// How long an engine has to end by itself.
const GRACE: Duration = Duration::from_secs(2);

/// How long to read what an engine has written before it ended.
const LAST_WORDS: Duration = Duration::from_secs(1);

/// How often to look whether a program that should end has ended.
const LOOK: Duration = Duration::from_millis(5);

/// How often to look whether a program still runs while calls wait for it.
const WATCH: Duration = Duration::from_millis(100);

const QUIT: &[u8] = b"{\"jsonrpc\":\"2.0\",\"method\":\"quit\"}\n";

#[derive(Serialize)]
struct Request {
    jsonrpc: &'static str,
    id: i64,
    method: &'static str,
    #[serde(skip_serializing_if = "Value::is_null")]
    params: Value,
}

pub(crate) struct Connection {
    next_id: AtomicI64,
    state: Mutex<State>,
    changed: Condvar,
    /// Ends when the engine has ended, and nothing more is read from it.
    gone: Arc<Call<Option<ExitStatus>>>,
}

struct State {
    /// The requests without an answer: method and call by id.
    open: HashMap<i64, (&'static str, Arc<dyn AnyCall>)>,
    /// To the thread that writes. `None` once the engine is to end, or has.
    to_engine: Option<Sender<Vec<u8>>>,
    /// Whether the engine has answered `initialize`, which is always the first answer.
    greeted: bool,
    /// Why every call fails from now on.
    over: Option<Error>,
    /// How many of the engine's outputs may still say something.
    outputs: usize,
}

impl Connection {
    /// Starts the threads over a pair of streams.
    pub(crate) fn over_streams(
        input: impl Read + Send + 'static,
        output: impl Write + Send + 'static,
    ) -> Arc<Self> {
        let connection = Self::start(input, output, 1);
        connection.spawn(|connection| connection.see_to_the_end(None));
        connection
    }

    /// Starts the threads for a program whose standard streams are all pipes.
    pub(crate) fn over_child(mut child: Child, stderr: impl Write + Send + 'static) -> Arc<Self> {
        let input = child.stdout.take().expect("stdout is a pipe");
        let output = child.stdin.take().expect("stdin is a pipe");
        let mut errors = child.stderr.take().expect("stderr is a pipe");
        let connection = Self::start(input, output, 2);
        connection.spawn(move |connection| {
            let copied = panic::catch_unwind(AssertUnwindSafe(|| {
                let mut stderr = stderr;
                io::copy(&mut errors, &mut stderr).and_then(|_| stderr.flush())
            }));
            // The engine must not wait for a writer that has failed. Whether by an error or by a
            // panic, it is gone, and nobody wants the rest.
            if !matches!(copied, Ok(Ok(()))) {
                let _ = io::copy(&mut errors, &mut io::sink());
            }
            connection.output_ended(connection.lock());
        });
        connection.spawn(|connection| connection.see_to_the_end(Some(child)));
        connection
    }

    fn start(
        input: impl Read + Send + 'static,
        output: impl Write + Send + 'static,
        outputs: usize,
    ) -> Arc<Self> {
        let (to_engine, lines) = mpsc::channel();
        let connection = Arc::new(Self {
            next_id: AtomicI64::new(1),
            state: Mutex::new(State {
                open: HashMap::new(),
                to_engine: Some(to_engine),
                greeted: false,
                over: None,
                outputs,
            }),
            changed: Condvar::new(),
            gone: Call::new(),
        });
        connection.spawn(|connection| connection.write(lines, output));
        connection.spawn(|connection| connection.read(input));
        connection
    }

    fn spawn(self: &Arc<Self>, work: impl FnOnce(&Self) + Send + 'static) {
        let connection = Arc::clone(self);
        thread::spawn(move || work(&connection));
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("nothing panics in here")
    }

    /// Sends a request. Its id, and the call that its answer ends.
    pub(crate) fn request<T: FromEngine + Clone + Send + 'static>(
        &self,
        method: &'static str,
        params: &impl Serialize,
    ) -> (i64, Arc<Call<T>>) {
        let call = Call::new();
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let line = write_request(id, method, params);

        let mut state = self.lock();
        if let Some(error) = &state.over {
            call.finish(Err(error.clone()));
            return (id, call);
        }
        match line {
            Err(error) => {
                call.finish(Err(error));
            }
            Ok(line) => {
                let any_call: Arc<dyn AnyCall> = call.clone();
                state.open.insert(id, (method, any_call));
                if state.open.len() == 1 {
                    // From now on somebody waits for the engine.
                    self.changed.notify_all();
                }
                if let Some(to_engine) = &state.to_engine {
                    // The thread that writes is gone only if the engine is; the call ends with it.
                    let _ = to_engine.send(line);
                }
            }
        }
        (id, call)
    }

    /// Ends the session as closed, if it has not ended. The call ends with the engine.
    pub(crate) fn close(&self) -> Arc<Call<Option<ExitStatus>>> {
        self.end(&Error::Closed);
        Arc::clone(&self.gone)
    }

    /// Every open call fails with this error, and every later one. The first error counts.
    fn end(&self, error: &Error) {
        let mut state = self.lock();
        if state.over.is_some() {
            return;
        }
        state.over = Some(error.clone());
        let open = std::mem::take(&mut state.open);
        self.hang_up(&mut state);
        drop(state);
        for (_, call) in open.into_values() {
            call.fail(error.clone());
        }
    }

    /// Asks the engine to end: `quit` behind what is still to be written, if it has answered at
    /// all, then the end of its input. The thread that sees to its end does the rest.
    fn hang_up(&self, state: &mut State) {
        if let Some(to_engine) = state.to_engine.take() {
            if state.greeted {
                let _ = to_engine.send(QUIT.to_vec());
            }
            self.changed.notify_all();
        }
    }

    fn write(&self, lines: Receiver<Vec<u8>>, mut output: impl Write) {
        for line in lines {
            let written = output.write_all(&line).and_then(|()| output.flush());
            if written.is_err() {
                break;
            }
        }
        drop(output);
        // An engine that does not read any more has ended or should. What it said is still read.
        self.hang_up(&mut self.lock());
    }

    fn read(&self, input: impl Read) {
        let mut input = BufReader::new(input);
        let mut line = Vec::new();
        while read_line(&mut input, &mut line) {
            let received = if line.len() > MOST_BYTES {
                Err("longer than 1 MiB".to_owned())
            } else if line.is_empty() {
                Ok(())
            } else {
                self.receive(&line)
            };
            if let Err(reason) = received {
                let start = &line[..line.len().min(200)];
                self.end(&Error::Broken {
                    reason,
                    line: String::from_utf8_lossy(start).into_owned(),
                });
                // It may have to say more before it reads that it should end.
                let _ = io::copy(&mut input, &mut io::sink());
                break;
            }
        }
        let mut state = self.lock();
        self.hang_up(&mut state);
        self.output_ended(state);
    }

    fn receive(&self, line: &[u8]) -> Result<(), Misfit> {
        let text = std::str::from_utf8(line).map_err(|error| error.to_string())?;
        let text = without_minus_zero(text.as_bytes());
        let message: Value = serde_json::from_slice(&text).map_err(|error| error.to_string())?;
        let Value::Object(mut message) = message else {
            return Err("no object".to_owned());
        };
        if message.get("jsonrpc") != Some(&"2.0".into()) {
            return Err("jsonrpc is not \"2.0\"".to_owned());
        }
        if let Some(id) = message.remove("id") {
            return self.receive_response(&id, message);
        }
        match message.get("method") {
            Some(Value::String(method)) if method == "progress" => {
                self.receive_progress(message.remove("params").unwrap_or_default(), line.len())
            }
            Some(Value::String(_)) => Ok(()),
            _ => Err("neither an id nor a method".to_owned()),
        }
    }

    fn receive_response(&self, id: &Value, mut message: Map<String, Value>) -> Result<(), Misfit> {
        let (id, _, call) = self.find(id)?;
        self.lock().greeted = true;
        match (message.remove("result"), message.remove("error")) {
            (Some(result), None) => call
                .answer(result)
                .map_err(|misfit| format!("result{misfit}"))?,
            (None, Some(error)) => {
                let error = EngineError::read(error).map_err(|misfit| format!("error{misfit}"))?;
                call.fail(Error::Engine(Box::new(error)));
            }
            (None, None) => return Err("neither a result nor an error".to_owned()),
            (Some(_), Some(_)) => return Err("both a result and an error".to_owned()),
        }
        self.lock().open.remove(&id);
        Ok(())
    }

    fn receive_progress(&self, params: Value, bytes: usize) -> Result<(), Misfit> {
        let search = params.get("search").ok_or("progress without a search")?;
        let (_, method, call) = self.find(search)?;
        if method != "search" {
            return Err("progress of something that is no search".to_owned());
        }
        let progress = ProgressParams::read(params).map_err(|misfit| format!("params{misfit}"))?;
        call.add_progress(progress, bytes);
        Ok(())
    }

    /// The open request with this id. Ours are whole numbers, so text is none of them.
    fn find(&self, id: &Value) -> Result<(i64, &'static str, Arc<dyn AnyCall>), Misfit> {
        id.as_i64()
            .and_then(|id| {
                let state = self.lock();
                let (method, call) = state.open.get(&id)?;
                Some((id, *method, Arc::clone(call)))
            })
            .ok_or_else(|| format!("no request with the id {id} is open"))
    }

    fn output_ended(&self, mut state: MutexGuard<'_, State>) {
        state.outputs -= 1;
        self.changed.notify_all();
    }

    /// Ends the session when the engine has ended, and the engine when the session has: if that
    /// takes too long, it is killed, and has no status.
    fn see_to_the_end(&self, mut child: Option<Child>) {
        let mut state = self.lock();
        let mut status = None;
        while state.to_engine.is_some() && status.is_none() {
            // Most often the end of a program is the end of its output. But its pipes may live on
            // in the hands of another program that it has started.
            state = if child.is_some() && !state.open.is_empty() {
                self.wait(state, WATCH)
            } else {
                self.changed.wait(state).expect("nothing panics in here")
            };
            status = status_of(&mut child);
        }
        self.hang_up(&mut state);

        let deadline = Instant::now() + GRACE;
        while status.is_none()
            && (child.is_some() || state.outputs > 0)
            && Instant::now() < deadline
        {
            state = self.wait(state, LOOK);
            status = status_of(&mut child);
        }
        if status.is_some() {
            let deadline = Instant::now() + LAST_WORDS;
            while state.outputs > 0 && Instant::now() < deadline {
                state = self.wait(state, LAST_WORDS);
            }
        }
        drop(state);
        if let (Some(child), None) = (&mut child, status) {
            // How it ends now is our doing, and says nothing about the engine.
            let _ = child.kill().and_then(|()| child.wait());
        }
        self.end(&Error::Ended { status });
        self.gone.finish(Ok(status));
    }

    /// Waits until something has changed, or for this time.
    fn wait<'a>(&self, state: MutexGuard<'a, State>, time: Duration) -> MutexGuard<'a, State> {
        let waited = self.changed.wait_timeout(state, time);
        waited.expect("nothing panics in here").0
    }
}

/// How the program has ended, if it has.
fn status_of(child: &mut Option<Child>) -> Option<ExitStatus> {
    child.as_mut()?.try_wait().ok()?
}

/// `serde_json` makes a fraction of `-0`, as of `-0.0`. But only the second is written as one: the
/// first is an integer, and does not need its sign.
fn without_minus_zero(line: &[u8]) -> Cow<'_, [u8]> {
    let mut line = Cow::Borrowed(line);
    if !line.windows(2).any(|pair| pair == b"-0") {
        return line;
    }
    let mut in_text = false;
    let mut at = 0;
    while at < line.len() {
        let in_exponent = matches!(line[..at], [.., b'e' | b'E']);
        match line[at..] {
            // The next one is escaped, whatever it is.
            [b'\\', ..] if in_text => at += 1,
            [b'"', ..] => in_text = !in_text,
            [b'-', b'0', b'0'..=b'9' | b'.' | b'e' | b'E', ..] => {}
            [b'-', b'0', ..] if !in_text && !in_exponent => line.to_mut()[at] = b' ',
            _ => {}
        }
        at += 1;
    }
    line
}

/// The line for a request, if it may be sent.
fn write_request(id: i64, method: &'static str, params: &impl Serialize) -> Result<Vec<u8>, Error> {
    let params = serde_json::to_value(params).expect("the types of the protocol can be written");
    check_params(method, &params).map_err(|reason| Error::Invalid { reason })?;
    let request = Request {
        jsonrpc: "2.0",
        id,
        method,
        params,
    };
    let mut line = serde_json::to_vec(&request).expect("a request can be written");
    if line.len() > MOST_BYTES {
        return Err(Error::TooLong { bytes: line.len() });
    }
    line.push(b'\n');
    Ok(line)
}

/// Reads up to the end of the next line, or as far as a message may go. `false` at the end of the
/// input, also if that is in the middle of a line.
fn read_line(input: &mut impl BufRead, line: &mut Vec<u8>) -> bool {
    line.clear();
    let most = MOST_BYTES + b"\r\n".len();
    if input.take(most as u64).read_until(b'\n', line).is_err() {
        return false;
    }
    if !line.ends_with(b"\n") {
        return line.len() == most;
    }
    line.pop();
    if line.ends_with(b"\r") {
        line.pop();
    }
    true
}
