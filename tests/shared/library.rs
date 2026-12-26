//! What the shared tests leave to each language.

use std::collections::HashMap;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use ugi_client::types::{ClientInfo, Format, Limits, OptionValue, Position, Rules, SearchParams};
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
    assert!(search.progress().next().is_some());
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

/// 1 MiB each, so that 16 of them may wait.
#[test]
fn a_program_that_takes_no_large_progress() {
    let mut stage = ready();
    let (search, id) = search(&mut stage);
    for nodes in 1..=40 {
        let mut message = progress(&id, nodes);
        message["params"]["x-pad"] = json!("");
        let missing = (1 << 20) - message.to_string().len();
        message["params"]["x-pad"] = json!("a".repeat(missing));
        stage.send(&message);
    }
    stage.send(&response(&id, &json!({"move": "done"})));
    search.wait().unwrap();
    assert!(nodes(search.progress()).into_iter().eq(25..=40));
}

#[test]
fn progress_belongs_to_a_search() {
    let mut stage = ready();
    let (ping, id) = ping(&mut stage);
    stage.send(&progress(&id, 1));
    assert!(matches!(ping.wait(), Err(Error::Broken { .. })));
}

/// Only a number is a number: `-0` in a text stays as it is, and `-0.0` is no integer.
#[test]
fn minus_zero() {
    let info = |name: &str, default: &str| {
        let mut info = spec("client/scenarios.json")["setups"]["ready"][3]["is"].take();
        info["engine"]["name"] = json!(name);
        let default = json!({"$number": default});
        info["options"] = json!([{"name": "o", "type": "integer", "default": default}]);
        info
    };
    for (name, default, end) in [
        ("[-0,\"-0", "-0", "result"),
        ("n\\", "-0", "result"),
        ("n", "-0.0", "fails"),
        ("n", "-0e0", "fails"),
        ("n", "-01", "fails"),
    ] {
        let mut stage = Stage::new();
        let mut last = json!({end: "open", "why": "broken"});
        last["is"] = json!({"engine": {"name": name}, "options": [{"default": 0}]});
        stage.play(&json!([
            {"call": "open", "as": "open"},
            {"read": {"method": "initialize", "params": "*"}, "as": "init"},
            {"write": {"jsonrpc": "2.0", "id": "$init", "result": info(name, default)}},
            {"engineEnds": true},
            last,
        ]));
    }

    // The sign of an exponent stays.
    let mut stage = ready();
    let (search, id) = search(&mut stage);
    let score = json!({"wdl": [{"$number": "1e-0"}, {"$number": "-0"}, 0]});
    let result = json!({"move": "done", "lines": [{"moves": ["done"], "score": score}]});
    stage.play(&json!([{"write": response(&id, &result)}]));
    let lines = search.wait().unwrap().lines.unwrap();
    let score = lines[0].score.as_ref().unwrap();
    assert_eq!(score.wdl, Some([1.0, 0.0, 0.0]));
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

/// Each is one thing wrong with params that are right otherwise.
#[test]
fn params_that_do_not_fit() {
    let mut stage = ready();
    let session = stage.session();
    let limit = Duration::from_secs(5);
    let assert_refused = |outcome: Option<Error>, reason: &str| {
        let Some(Error::Invalid { reason: said }) = &outcome else {
            panic!("{reason} was not refused, but {outcome:?}");
        };
        assert!(said.contains(reason), "{said:?} should say {reason:?}");
    };

    let big = json!(1_u64 << 53);
    let clock = |clock: Value| json!({"white": clock, "black": {"remainingMs": 0}});
    let start = |board: &str, hand: Value| {
        let hands = json!({"white": hand, "black": {}});
        json!({"moves": [], "start": {"board": board, "hands": hands, "turn": "white"}})
    };
    let empty = "9/9/9/9/9/9/9/9/9";
    for (field, value, reason) in [
        ("limits", json!({}), "limits has no limit"),
        ("limits", json!({"infinite": false}), "limits.infinite"),
        (
            "limits",
            json!({"infinite": true, "depth": 1}),
            "limits.infinite",
        ),
        ("limits", json!({"timeMs": big}), "limits.timeMs"),
        ("limits", json!({"nodes": big}), "limits.nodes"),
        ("limits", json!({"depth": big}), "limits.depth"),
        (
            "limits",
            json!({"clock": clock(json!({"remainingMs": big}))}),
            "limits.clock.white.remainingMs",
        ),
        ("lines", big.clone(), "lines"),
        ("only", json!([]), "only"),
        ("seed", json!(-(1_i64 << 53)), "seed"),
        (
            "rules",
            json!({"format": "intro", "ruleset": ""}),
            "rules.ruleset",
        ),
        (
            "rules",
            json!({"format": "intro", "ruleset": {"plyLimit": big}}),
            "rules.ruleset.plyLimit",
        ),
        ("position", start("9/9", json!({})), "position.start.board"),
        (
            "position",
            start(empty, json!({"p": 1})),
            "start.hands.white",
        ),
        (
            "position",
            start(empty, json!({"P": big})),
            "start.hands.white.P",
        ),
    ] {
        let mut params = json!({
            "rules": {"format": "advanced", "ruleset": "ligungi-0.26"},
            "position": {"moves": []},
            "limits": {"depth": 1},
        });
        params[field] = value;
        let search = session.search(&typed(&params));
        assert!(search.is_finished());
        assert_refused(search.wait_timeout(limit).err(), reason);
    }

    for value in [
        OptionValue::Integer(1 << 53),
        OptionValue::Number(f64::NAN),
        OptionValue::Number(f64::INFINITY),
    ] {
        let options = HashMap::from([("size".to_owned(), value)]);
        let outcome = session.set_options(options).wait_timeout(limit);
        assert_refused(outcome.err(), "params.options.size");
    }
    let rules = Rules::new(Format::Intro, "");
    let legal_moves = session.legal_moves(&rules, &Position::new(["done"]));
    assert_refused(
        legal_moves.wait_timeout(limit).err(),
        "params.rules.ruleset",
    );

    stage.play(&json!([{"silent": true}]));
    let (search, _) = search(&mut stage);
    let clock = typed(&clock(json!({"remainingMs": 0, "byoyomiMs": big})));
    let outcome = search.ponder_hit(Some(clock)).wait_timeout(limit);
    assert_refused(outcome.err(), "params.clock.white.byoyomiMs");
    stage.play(&json!([{"silent": true}]));
    assert_alive(&mut stage);
}

/// The library knows no rules, and leaves to the engine what the schema does not say.
#[test]
fn params_that_only_the_engine_can_judge() {
    let mut stage = ready();
    // Ranks of eight squares and of ten.
    let board = "8/PPPPPPPPPP/9/9/9/9/9/9/9";
    let start = json!({"board": board, "hands": {"white": {}, "black": {}}, "turn": "white"});
    let position = json!({"start": start, "moves": ["nonsense", ""]});
    let rules = json!({"format": "advanced", "ruleset": "nobody-1.0"});
    let session = stage.session();
    let _ = session.legal_moves(&typed(&rules), &typed(&position));
    let params = json!({"rules": rules, "position": position});
    stage.read(&json!({"method": "legalMoves", "params": params}));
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
