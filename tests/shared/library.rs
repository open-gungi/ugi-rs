//! What the shared tests leave to each language.

use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use ugi_client::types::{ClientInfo, Format, Limits, Position, Rules, SearchParams};
use ugi_client::{Connecting, Error, Pending, Progress, Search, Session};

use crate::stage::{Stage, spec, typed};
use crate::streams::stream;

fn ready() -> Stage {
    let mut stage = Stage::new();
    stage.play(&json!([{"setup": "ready"}]));
    stage
}

/// Begins a search, and says its id.
fn search(stage: &mut Stage) -> (Search, Value) {
    let rules = Rules::new(Format::Advanced, "ligungi-0.26");
    let limits = Limits {
        infinite: Some(true),
        ..Limits::default()
    };
    let params = SearchParams::new(rules, Position::new(["M*e1", "M*e9"]), limits);
    let search = stage.session().search(&params);
    let id = stage.read(&json!({"method": "search", "params": "*"}));
    (search, id.unwrap())
}

/// Sends a `ping`, and says its id.
fn ping(stage: &mut Stage) -> (Pending<()>, Value) {
    let ping = stage.session().ping();
    let id = stage.read(&json!({"method": "ping"}));
    (ping, id.unwrap())
}

fn response(id: &Value, result: &Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn progress(id: &Value, nodes: u64) -> Value {
    let params = json!({"search": id, "stats": {"nodes": nodes}});
    json!({"jsonrpc": "2.0", "method": "progress", "params": params})
}

fn assert_alive(stage: &mut Stage) {
    let (ping, id) = ping(stage);
    stage.send(&response(&id, &json!({})));
    ping.wait().unwrap();
}

fn nodes(progress: Progress) -> Vec<u64> {
    let stats = progress.map(|progress| progress.stats.unwrap());
    stats.map(|stats| stats.nodes.unwrap()).collect()
}

#[test]
fn a_dropped_search_is_discarded() {
    let mut stage = ready();
    let (search, id) = search(&mut stage);
    let taken = search.progress();
    drop(search);
    let stop = json!({"method": "stop", "params": {"search": id, "discard": true}});
    let stop = stage.read(&stop).unwrap();
    assert!(nodes(taken).is_empty());

    stage.send(&progress(&id, 1));
    let cancelled = json!({"code": 8, "message": "", "data": {"kind": "cancelled"}});
    stage.send(&json!({"jsonrpc": "2.0", "id": id, "error": cancelled}));
    stage.send(&response(&stop, &json!({"stopped": true})));
    assert_alive(&mut stage);
}

#[test]
fn a_search_that_has_ended_is_not_stopped() {
    let mut stage = ready();
    let (search, id) = search(&mut stage);
    stage.send(&response(&id, &json!({"move": "done"})));
    assert_eq!(search.wait().unwrap().move_, "done");
    assert!(search.is_finished());
    drop(search);
    stage.play(&json!([{"silent": true}]));
}

#[test]
fn the_answer_to_a_dropped_call_does_no_harm() {
    let mut stage = ready();
    let (ping, id) = ping(&mut stage);
    drop(ping);
    stage.send(&response(&id, &json!({})));
    assert_alive(&mut stage);
}

#[test]
fn a_time_limit_ends_the_call() {
    let mut stage = ready();
    let (ping, id) = ping(&mut stage);
    assert!(!ping.is_finished());
    let limit = Duration::from_millis(1);
    assert!(matches!(ping.wait_timeout(limit), Err(Error::Timeout)));
    stage.send(&response(&id, &json!({})));
    assert_alive(&mut stage);
    assert!(ping.is_finished());
    assert!(matches!(ping.wait(), Err(Error::Timeout)));
}

#[test]
fn a_time_limit_ends_the_search() {
    let mut stage = ready();
    let (search, id) = search(&mut stage);
    stage.send(&progress(&id, 1));
    assert_eq!(search.progress().next().unwrap().search, typed(&id));
    let limit = Duration::from_millis(1);
    assert!(matches!(search.wait_timeout(limit), Err(Error::Timeout)));
    let stop = json!({"method": "stop", "params": {"search": id, "discard": true}});
    stage.read(&stop);

    stage.send(&progress(&id, 2));
    stage.send(&response(&id, &json!({"move": "done"})));
    assert_alive(&mut stage);
    assert!(nodes(search.progress()).is_empty());
    assert!(matches!(search.wait(), Err(Error::Timeout)));
}

#[test]
fn dropping_the_session_closes_it() {
    let mut stage = ready();
    let (search, _) = search(&mut stage);
    let session = stage.take_session();
    let dropped = thread::spawn(move || drop(session));
    stage.input_closed();
    assert!(matches!(search.wait(), Err(Error::Closed)));
    assert!(matches!(search.stop().wait(), Err(Error::Closed)));
    stage.play(&json!([{"engineEnds": true}]));
    dropped.join().unwrap();
}

#[test]
fn a_program_that_takes_no_progress() {
    let mut stage = ready();
    let (few, id) = search(&mut stage);
    for nodes in 1..=63 {
        stage.send(&progress(&id, nodes));
    }
    stage.send(&response(&id, &json!({"move": "done"})));
    few.wait().unwrap();
    assert!(nodes(few.progress()).into_iter().eq(1..=63));

    let (many, id) = search(&mut stage);
    for nodes in 1..=5000 {
        stage.send(&progress(&id, nodes));
    }
    stage.send(&response(&id, &json!({"move": "done"})));
    many.wait().unwrap();
    let nodes = nodes(many.progress());
    assert!((64..=1000).contains(&nodes.len()), "{}", nodes.len());
    assert!(nodes.is_sorted());
    assert_eq!(nodes.last(), Some(&5000));
}

#[test]
fn progress_belongs_to_a_search() {
    let mut stage = ready();
    let (ping, id) = ping(&mut stage);
    stage.send(&progress(&id, 1));
    assert!(matches!(ping.wait(), Err(Error::Broken { .. })));
}

#[test]
fn an_error_says_what_was_read() {
    let mut stage = ready();
    let (search, id) = search(&mut stage);
    let line = response(&id, &json!({"move": "done", "stats": {"nodes": -1}}));
    stage.send(&line);
    let error = search.wait().unwrap_err();
    assert!(error.to_string().contains("result.stats.nodes"), "{error}");
    let Error::Broken { line: start, .. } = error else {
        panic!("{error:?}");
    };
    assert_eq!(start, line.to_string());
}

/// The input of an engine that takes so many lines and then closes it.
struct Deaf {
    lines_left: usize,
}

impl Write for Deaf {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.lines_left == 0 {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.lines_left -= 1;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn an_engine_that_does_not_read_any_more() {
    let (mut to_library, input) = stream();
    let mut send = |id: i64, result: &Value| {
        let line = response(&json!(id), result);
        writeln!(to_library, "{line}").unwrap();
    };
    let connecting = Session::connect(input, Deaf { lines_left: 2 }, ClientInfo::new("Test"));
    send(
        1,
        &spec("client/scenarios.json")["setups"]["ready"][3]["is"],
    );
    let session = connecting.wait().unwrap();
    let first = session.ping();
    let second = session.ping();
    // What it still says is read.
    send(2, &json!({}));
    first.wait().unwrap();
    assert!(matches!(second.wait(), Err(Error::Ended { status: None })));
}

#[test]
fn threads_may_share_everything() {
    fn shared<T: Send + Sync + 'static>() {}
    shared::<Session>();
    shared::<Search>();
    shared::<Connecting>();
    shared::<Pending<()>>();
    shared::<Progress>();
    shared::<Error>();
}
