//! Plays the steps of `spec/client/scenarios.json`, which section 3.1 of `client.md` explains.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use ugi_client::types::{ClientInfo, Clock, ProgressParams, SearchParams};
use ugi_client::{Error, Pending, Search, Session};

use crate::streams::{Gate, Gated, Reader, Writer, stream};

/// How long a step looks whether nothing happens.
const LOOK: Duration = Duration::from_millis(50);

type Outcome = Result<Value, Error>;

/// Something that a thread will say once.
struct Later<T> {
    source: Receiver<T>,
    said: Option<T>,
}

impl<T> Later<T> {
    fn new(source: Receiver<T>) -> Self {
        Self { source, said: None }
    }

    fn within(&mut self, limit: Duration) -> Option<&T> {
        if self.said.is_none() {
            self.said = self.source.recv_timeout(limit).ok();
        }
        self.said.as_ref()
    }
}

struct Taken {
    progress: Arc<Mutex<Vec<ProgressParams>>>,
    all: Later<()>,
}

pub struct Stage {
    setups: Value,
    /// How long a step waits for what has to come.
    patience: Duration,
    to_library: Option<Writer>,
    from_library: Receiver<Value>,
    /// Messages behind which the input was closed, and that no step has read.
    unread: Vec<Value>,
    ids: HashMap<String, Value>,
    seen: HashSet<String>,
    streams: Option<(Reader, Gated)>,
    /// Shut while the engine does not read.
    gate: Arc<Gate>,
    session: Option<Later<Arc<Session>>>,
    searches: HashMap<String, Arc<Search>>,
    outcomes: HashMap<String, Later<Outcome>>,
    taken: HashMap<String, Taken>,
}

/// Reads one of the shared files.
pub fn spec(name: &str) -> Value {
    let path = format!("{}/spec/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).expect("the file is there");
    serde_json::from_str(&text).expect("the file is JSON")
}

impl Stage {
    pub fn new() -> Self {
        let (to_library, input) = stream();
        let (output, from_library) = stream();
        let gate = Arc::new(Gate::default());
        let output = Gated {
            to: output,
            gate: Arc::clone(&gate),
        };
        let (lines, messages) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(from_library).lines() {
                let message = serde_json::from_str(&line.unwrap()).expect("the library sends JSON");
                if lines.send(message).is_err() {
                    return;
                }
            }
        });
        Self {
            setups: spec("client/scenarios.json")["setups"].take(),
            patience: Duration::from_secs(5),
            to_library: Some(to_library),
            from_library: messages,
            unread: Vec::new(),
            ids: HashMap::new(),
            seen: HashSet::new(),
            streams: Some((input, output)),
            gate,
            session: None,
            searches: HashMap::new(),
            outcomes: HashMap::new(),
            taken: HashMap::new(),
        }
    }

    pub fn play(&mut self, steps: &Value) {
        for step in steps.as_array().expect("a list of steps") {
            self.step(step);
        }
    }

    fn step(&mut self, step: &Value) {
        let step = step.as_object().expect("a step is an object");
        let text = |name: &str| step.get(name).and_then(Value::as_str);
        let known = |name: &str| step.contains_key(name);
        if let Some(setup) = text("setup") {
            let steps = self.setups[setup].clone();
            self.play(&steps);
        } else if let Some(method) = text("call") {
            let limit = step.get("timeoutMs").and_then(Value::as_u64);
            let args = with_repeats(step.get("args").unwrap_or(&json!({})));
            self.call(
                method,
                text("as").unwrap(),
                &args,
                limit.map(Duration::from_millis),
            );
        } else if let Some(expected) = step.get("read") {
            let id = self.read(expected);
            if let Some(name) = text("as") {
                self.ids.insert(name.to_owned(), id.expect("an id"));
            }
        } else if let Some(message) = step.get("write") {
            let mut line = with_numbers(&self.with_ids(message).to_string());
            line.push_str(text("end").unwrap_or("\n"));
            let pieces = step.get("pieces").and_then(Value::as_u64);
            let size = pieces.map_or(line.len(), |size| usize::try_from(size).unwrap());
            for piece in line.as_bytes().chunks(size) {
                self.write(piece);
            }
        } else if let Some(messages) = step.get("writeAll") {
            let mut lines = String::new();
            for message in messages.as_array().unwrap() {
                lines += &self.with_ids(message).to_string();
                lines.push('\n');
            }
            self.write(lines.as_bytes());
        } else if let Some(text) = step.get("writeText") {
            self.write(with_repeats(text).as_str().unwrap().as_bytes());
        } else if let Some(hex) = text("writeHex") {
            let bytes: Result<Vec<u8>, _> = (0..hex.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&hex[at..at + 2], 16))
                .collect();
            self.write(&bytes.unwrap());
        } else if let Some(length) = step.get("writeLong") {
            let length = usize::try_from(length.as_u64().unwrap()).unwrap();
            let line = |pad: &str| {
                let id = &self.ids["s"];
                format!(
                    r#"{{"jsonrpc":"2.0","method":"progress","params":{{"search":{id},"x-pad":"{pad}"}}}}"#
                )
            };
            let line = line(&"a".repeat(length - line("").len()));
            assert_eq!(line.len(), length);
            self.write(line.as_bytes());
            self.write(b"\n");
        } else if let Some(count) = step.get("writeMany") {
            self.patience = Duration::from_secs(30);
            let id = self.ids[text("of").unwrap()].clone();
            for nodes in 1..=count.as_u64().unwrap() {
                let params = json!({"search": id, "stats": {"nodes": nodes}});
                let message = json!({"jsonrpc": "2.0", "method": "progress", "params": params});
                self.write(format!("{message}\n").as_bytes());
            }
        } else if let Some(name) = text("result") {
            match self.outcome(name) {
                Ok(result) => assert_like(&step["is"], &result),
                Err(error) => panic!("{name} failed: {error}"),
            }
        } else if let Some(name) = text("error") {
            match self.outcome(name) {
                Err(Error::Engine(error)) => assert_error(&step["is"], &json!(error)),
                other => panic!("{name} should end with an error of the engine, not {other:?}"),
            }
        } else if let Some(name) = text("fails") {
            let outcome = self.outcome(name);
            assert_eq!(why(&outcome), step["why"], "{name}: {outcome:?}");
        } else if let Some(name) = text("progress") {
            self.progress(name, step);
        } else if let Some(name) = text("open") {
            let outcome = self.outcomes.get_mut(name).unwrap().within(LOOK);
            assert!(outcome.is_none(), "{name} has ended: {outcome:?}");
        } else if known("silent") {
            let sent = self.from_library.recv_timeout(LOOK);
            assert!(sent.is_err(), "the library sent {sent:?}");
            assert!(self.unread.is_empty(), "the library sent {:?}", self.unread);
        } else if known("engineStopsReading") {
            self.gate.shut(true);
        } else if known("engineReadsOn") {
            self.gate.shut(false);
        } else if known("engineEnds") {
            self.to_library = None;
        } else if known("inputClosed") {
            self.input_closed();
        } else {
            panic!("unknown step {step:?}");
        }
    }

    fn call(&mut self, method: &str, name: &str, args: &Value, limit: Option<Duration>) {
        if method == "open" {
            let (input, output) = self.streams.take().expect("opened once");
            let connecting = Session::connect(input, output, ClientInfo::new("Test"));
            let (sender, session) = mpsc::channel();
            self.session = Some(Later::new(session));
            self.watch(name, move || {
                let session = match limit {
                    Some(limit) => connecting.wait_timeout(limit),
                    None => connecting.wait(),
                }?;
                let info = json!(session.info());
                let _ = sender.send(Arc::new(session));
                Ok(info)
            });
            return;
        }
        let session = self.session();
        let of = args["of"]
            .as_str()
            .map(|name| Arc::clone(&self.searches[name]));
        match method {
            "ping" => self.watch(name, wait_for(session.ping(), limit)),
            "setOptions" => {
                let options = typed(&args["options"]);
                self.watch(name, wait_for(session.set_options(options), limit));
            }
            "legalMoves" => {
                let call = session.legal_moves(&typed(&args["rules"]), &typed(&args["position"]));
                self.watch(name, wait_for(call, limit));
            }
            "stop" => {
                let call = match args["discard"].as_bool() {
                    Some(true) => of.unwrap().discard(),
                    _ => of.unwrap().stop(),
                };
                self.watch(name, wait_for(call, limit));
            }
            "ponderHit" => {
                let clock: Option<Clock> = args.get("clock").map(typed);
                self.watch(name, wait_for(of.unwrap().ponder_hit(clock), limit));
            }
            "close" => {
                let call = session.close();
                self.watch(name, move || call.wait().map(|_| json!({})));
            }
            "search" => {
                let search = Arc::new(session.search(&typed::<SearchParams>(args)));
                self.searches.insert(name.to_owned(), Arc::clone(&search));
                self.take_progress(name, &search);
                self.watch(name, move || {
                    let result = match limit {
                        Some(limit) => search.wait_timeout(limit),
                        None => search.wait(),
                    };
                    result.map(|result| json!(result))
                });
            }
            _ => panic!("unknown method {method}"),
        }
    }

    pub fn session(&mut self) -> Arc<Session> {
        let session = self.session.as_mut().expect("the session was opened");
        Arc::clone(session.within(self.patience).expect("the session is open"))
    }

    /// The session itself, once nobody else has it.
    pub fn take_session(&mut self) -> Session {
        let session = self.session();
        self.session = None;
        Arc::into_inner(session).expect("nobody else has the session")
    }

    fn watch(&mut self, name: &str, wait: impl FnOnce() -> Outcome + Send + 'static) {
        let (sender, outcome) = mpsc::channel();
        thread::spawn(move || sender.send(wait()));
        self.outcomes.insert(name.to_owned(), Later::new(outcome));
    }

    fn take_progress(&mut self, name: &str, search: &Search) {
        let progress = Arc::new(Mutex::new(Vec::new()));
        let (sender, all) = mpsc::channel();
        let taken = Arc::clone(&progress);
        let source = search.progress();
        thread::spawn(move || {
            source.for_each(|progress| taken.lock().unwrap().push(progress));
            let _ = sender.send(());
        });
        let all = Later::new(all);
        self.taken.insert(name.to_owned(), Taken { progress, all });
    }

    fn outcome(&mut self, name: &str) -> Outcome {
        let outcome = self.outcomes.get_mut(name).expect("the call was made");
        let outcome = outcome.within(self.patience);
        outcome
            .unwrap_or_else(|| panic!("{name} does not end"))
            .clone()
    }

    /// All the progress of a search that has ended.
    pub fn all_progress(&mut self, name: &str) -> Vec<ProgressParams> {
        let taken = self.taken.get_mut(name).expect("the search was made");
        let end = taken.all.within(self.patience);
        assert!(end.is_some(), "the progress of {name} does not end");
        taken.progress.lock().unwrap().clone()
    }

    fn progress(&mut self, name: &str, step: &Map<String, Value>) {
        let ended = self.outcomes.get_mut(name).unwrap().within(Duration::ZERO);
        if ended.is_some() {
            self.all_progress(name);
        }
        let progress = Arc::clone(&self.taken[name].progress);
        let nodes = || -> Vec<u64> {
            let progress = progress.lock().unwrap();
            let stats = progress
                .iter()
                .filter_map(|progress| progress.stats.as_ref());
            stats.map(|stats| stats.nodes.unwrap()).collect()
        };
        let fits = |nodes: &[u64]| match step.get("last") {
            Some(last) => {
                nodes.last().map(|&n| json!(n)).as_ref() == Some(last) && nodes.is_sorted()
            }
            None => json!(nodes) == step["nodes"],
        };
        let deadline = Instant::now() + self.patience;
        while !fits(&nodes()) {
            assert!(
                Instant::now() < deadline,
                "progress of {name}: {:?}",
                nodes()
            );
            thread::sleep(Duration::from_millis(1));
        }
    }

    /// The next message, which has to be this one. Its id, if it has one.
    pub fn read(&mut self, expected: &Value) -> Option<Value> {
        let message = self.from_library.recv_timeout(self.patience);
        let mut message = message.unwrap_or_else(|_| panic!("the library should send {expected}"));
        let message = message.as_object_mut().expect("a message is an object");
        let id = message.remove("id");
        if let Some(id) = &id {
            assert!(
                self.seen.insert(id.to_string()),
                "the id {id} is used twice"
            );
        }
        assert_eq!(message.remove("jsonrpc"), Some(json!("2.0")));
        assert_eq!(message.remove("method").as_ref(), expected.get("method"));
        let params = message.remove("params").unwrap_or(json!({}));
        assert!(message.is_empty(), "unknown fields: {message:?}");
        let expected = with_repeats(expected.get("params").unwrap_or(&json!({})));
        assert_same(&self.with_ids(&expected), &params);
        id
    }

    fn write(&mut self, bytes: &[u8]) {
        let to_library = self.to_library.as_mut().expect("the engine has not ended");
        // The library may have stopped to read, after nonsense.
        let _ = to_library.write_all(bytes);
    }

    /// The engine sends this message.
    pub fn send(&mut self, message: &Value) {
        self.write(format!("{message}\n").as_bytes());
    }

    /// The library may say `quit` before it closes the input, and nothing else.
    pub fn input_closed(&mut self) {
        loop {
            match self.from_library.recv_timeout(self.patience) {
                Ok(message) => {
                    assert_eq!(message, json!({"jsonrpc": "2.0", "method": "quit"}));
                    self.unread.push(message);
                }
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => panic!("the input is not closed"),
            }
        }
    }

    /// Puts ids in the place of their names.
    fn with_ids(&self, value: &Value) -> Value {
        match value {
            Value::String(text) => match text.strip_prefix('$') {
                Some(name) => match name.strip_prefix('~') {
                    Some(name) => as_other_type(&self.ids[name]),
                    None => self.ids[name].clone(),
                },
                None => value.clone(),
            },
            Value::Object(fields) if fields.contains_key("$number") => {
                json!(format!("$number {}", fields["$number"].as_str().unwrap()))
            }
            _ => map(value, |value| self.with_ids(value)),
        }
    }
}

/// Writes `"$number -0"` as the number that it stands for.
fn with_numbers(text: &str) -> String {
    let mut parts = text.split("\"$number ");
    let mut line = parts.next().unwrap().to_owned();
    for part in parts {
        line += &part.replacen('"', "", 1);
    }
    line
}

fn as_other_type(id: &Value) -> Value {
    match id {
        Value::Number(number) => json!(number.to_string()),
        Value::String(text) => match text.parse::<i64>() {
            Ok(number) => json!(number),
            Err(_) => json!(format!("{text} ")),
        },
        _ => panic!("{id} is no id"),
    }
}

/// Writes out each `{"$repeat": [text, count]}`.
fn with_repeats(value: &Value) -> Value {
    match value.get("$repeat") {
        Some(repeat) => {
            let count = usize::try_from(repeat[1].as_u64().unwrap()).unwrap();
            json!(repeat[0].as_str().unwrap().repeat(count))
        }
        None => map(value, with_repeats),
    }
}

fn map(value: &Value, f: impl Fn(&Value) -> Value) -> Value {
    match value {
        Value::Array(items) => items.iter().map(f).collect(),
        Value::Object(fields) => {
            let fields = fields.iter().map(|(name, value)| (name.clone(), f(value)));
            fields.collect()
        }
        _ => value.clone(),
    }
}

pub fn typed<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).expect("the args fit the types")
}

fn wait_for<T>(call: Pending<T>, limit: Option<Duration>) -> impl FnOnce() -> Outcome + Send
where
    T: Clone + Send + serde::Serialize + 'static,
{
    move || {
        let result = match limit {
            Some(limit) => call.wait_timeout(limit),
            None => call.wait(),
        }?;
        // `()` stands for a result without fields.
        let result = json!(result);
        Ok(if result.is_null() { json!({}) } else { result })
    }
}

fn why(outcome: &Outcome) -> &'static str {
    match outcome {
        Ok(_) => "a result",
        Err(Error::Broken { .. }) => "broken",
        Err(Error::Ended { .. }) => "ended",
        Err(Error::Closed) => "closed",
        Err(Error::Timeout) => "timeout",
        Err(Error::TooLong { .. }) => "tooLong",
        Err(Error::Invalid { .. }) => "invalid",
        Err(_) => "another error",
    }
}

/// The same value to the last field and type of number. `"*"` stands for any.
fn assert_same(expected: &Value, value: &Value) {
    if expected == "*" {
        return;
    }
    if let (Value::Object(fields), Value::Object(others)) = (expected, value) {
        let names: Vec<_> = fields.keys().collect();
        assert_eq!(names, others.keys().collect::<Vec<_>>(), "in {value}");
        fields
            .iter()
            .for_each(|(name, field)| assert_same(field, &others[name]));
    } else {
        // A long text would fill the screen.
        assert!(
            expected == value,
            "{:.200} should be {expected:.200}",
            value.to_string()
        );
    }
}

/// Every field that is expected is there with its value, but for those that no type has.
pub fn assert_like(expected: &Value, value: &Value) {
    match expected {
        Value::Object(fields) => {
            let known = |name: &str| name != "later" && !name.starts_with("x-");
            for (name, field) in fields.iter().filter(|(name, _)| known(name)) {
                // `None` stands for the winner of a draw, too.
                assert_like(field, value.get(name).unwrap_or(&Value::Null));
            }
        }
        Value::Array(items) => {
            assert_eq!(
                Some(items.len()),
                value.as_array().map(Vec::len),
                "in {value}"
            );
            let others = value.as_array().unwrap();
            items
                .iter()
                .zip(others)
                .for_each(|(item, other)| assert_like(item, other));
        }
        // 1 and 1.0 are the same number.
        Value::Number(number) => assert_eq!(number.as_f64(), value.as_f64()),
        _ => assert_eq!(expected, value),
    }
}

/// `expected` has the kind beside the code, and `data` without it.
fn assert_error(expected: &Value, error: &Value) {
    assert_eq!(expected["code"], error["code"]);
    assert_eq!(expected["message"], error["message"]);
    assert_eq!(expected["kind"], error["data"]["kind"]);
    if let Some(data) = expected.get("data") {
        assert_like(data, &error["data"]);
    }
}
