//! Section 3.2 of `client.md`.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use ugi_client::types::{
    LegalMovesParams, PonderHitParams, SearchParams, SetOptionsParams, StopParams,
};
use ugi_client::{Action, Betray, Board, Move, Square};

use crate::stage::{Stage, assert_like, spec, typed};

fn vectors(list: &str) -> Vec<Value> {
    let mut file = spec("client/vectors.json");
    let vectors: Vec<Value> = typed(&file[list].take());
    assert!(!vectors.is_empty());
    vectors
}

/// The steps up to where the engine answers the call `c`.
fn call_with_answer(kind: &str) -> Value {
    let rules = json!({"format": "advanced", "ruleset": "ligungi-0.26"});
    let position = json!({"moves": []});
    let (method, args) = match kind {
        "InitializeResult" => {
            return json!([
                {"call": "open", "as": "c"},
                {"read": {"method": "initialize", "params": "*"}, "as": "c"},
            ]);
        }
        "PingResult" => ("ping", json!({})),
        "LegalMovesResult" => ("legalMoves", json!({"rules": rules, "position": position})),
        "StopResult" => {
            return json!([
                {"setup": "searching"},
                {"call": "stop", "as": "c", "args": {"of": "s"}},
                {"read": {"method": "stop", "params": "*"}, "as": "c"},
            ]);
        }
        "SearchResult" | "Progress" | "Error" => (
            "search",
            json!({"rules": rules, "position": position, "limits": {"depth": 1}}),
        ),
        _ => panic!("unknown type {kind}"),
    };
    json!([
        {"setup": "ready"},
        {"call": method, "as": "c", "args": args},
        {"read": {"method": method, "params": "*"}, "as": "c"},
    ])
}

#[test]
fn results() {
    for vector in vectors("results") {
        let ok = vector["ok"].as_bool().unwrap();
        result(vector["type"].as_str().unwrap(), &vector["value"], ok);
    }
}

/// The engine sends this value: it reaches the program, or ends the session as broken.
fn result(kind: &str, value: &Value, ok: bool) {
    println!("{kind}, {ok}: {value}");
    let (message, end) = match kind {
        "Progress" => {
            let mut params = value.clone();
            params["search"] = json!("$c");
            let message = json!({"jsonrpc": "2.0", "method": "progress", "params": params});
            (message, json!({"open": "c"}))
        }
        "Error" => {
            let mut expected = value.clone();
            expected["kind"] = value["data"]["kind"].clone();
            let message = json!({"jsonrpc": "2.0", "id": "$c", "error": value});
            (message, json!({"error": "c", "is": expected}))
        }
        _ => {
            let message = json!({"jsonrpc": "2.0", "id": "$c", "result": value});
            (message, json!({"result": "c", "is": value}))
        }
    };
    let mut stage = Stage::new();
    stage.play(&call_with_answer(kind));
    stage.play(&json!([{"write": message}]));
    if !ok {
        stage.play(&json!([{"engineEnds": true}, {"fails": "c", "why": "broken"}]));
        return;
    }
    stage.play(&json!([end]));
    if kind == "Progress" {
        let result = json!({"jsonrpc": "2.0", "id": "$c", "result": {"move": "done"}});
        stage.play(&json!([{"write": result}, {"result": "c", "is": {}}]));
        let progress = json!(stage.all_progress("c"));
        assert_eq!(progress.as_array().unwrap().len(), 1);
        assert_like(value, &progress[0]);
    }
}

/// What the schema says and no vector shows.
#[test]
fn more_results() {
    let search = |field: &str, value: Value| json!({"move": "done", field: value});
    result(
        "SearchResult",
        &search("stats", json!({"nodes": 3.0})),
        false,
    );
    result(
        "SearchResult",
        &search("stats", json!({"nodes": null})),
        false,
    );
    result("SearchResult", &search("lines", json!(null)), false);
    let score = |score: Value| search("lines", json!([{"moves": ["done"], "score": score}]));
    result("SearchResult", &score(json!({"wdl": [0, 0, 1]})), true);
    result("SearchResult", &score(json!({"wdl": [0, 0, 1, 0]})), false);
    result("SearchResult", &score(json!(null)), false);
    result("SearchResult", &score(json!([])), false);

    let on = json!({"over": false});
    let over = json!({"over": true, "winner": null, "reason": "repetition"});
    let legal = |moves: Value, status: &Value| json!({"moves": moves, "status": status});
    let with_turn = |mut result: Value| {
        result["turn"] = json!("white");
        result
    };
    let kind = "LegalMovesResult";
    result(kind, &with_turn(legal(json!([]), &on)), true);
    result(kind, &with_turn(legal(json!(["a1b1", "a1b1"]), &on)), false);
    result(kind, &with_turn(legal(json!([]), &over)), false);
    result(kind, &legal(json!(["done"]), &over), false);
    // Only the end of a game has a winner and a reason, so this says nothing.
    let nobody = json!({"over": false, "winner": null, "reason": null});
    result(kind, &with_turn(legal(json!([]), &nobody)), true);

    let info = |field: &str, value: Value| {
        let mut info = json!({
            "version": "0.1",
            "engine": {"name": "n"},
            "rules": [{"format": "f", "ruleset": "r"}],
            "limits": ["timeMs"],
            "features": [],
            "options": [],
        });
        info[field] = value;
        info
    };
    let kind = "InitializeResult";
    result(kind, &info("limits", json!(["timeMs", "timeMs"])), false);
    result(kind, &info("features", json!(["a", "a"])), false);
    let option = |kind: &str, default: Value| {
        info(
            "options",
            json!([{"name": "o", "type": kind, "default": default}]),
        )
    };
    for (option_type, right, wrong) in [
        ("boolean", json!(true), json!(1)),
        ("integer", json!(1), json!(1.5)),
        ("number", json!(1), json!("1")),
        ("string", json!(""), json!(false)),
        ("later", json!("x"), json!(null)),
    ] {
        result(kind, &option(option_type, right), true);
        result(kind, &option(option_type, wrong), false);
    }
    // 2^53, one more than every language can hold.
    let bound = |kind: &str, name: &str, value: Value| {
        info(
            "options",
            json!([{"name": "o", "type": kind, "default": 0, name: value}]),
        )
    };
    for name in ["default", "min", "max"] {
        result(
            kind,
            &bound("integer", name, json!((1_u64 << 53) - 1)),
            true,
        );
        result(kind, &bound("integer", name, json!(1_u64 << 53)), false);
        result(kind, &bound("integer", name, json!(-(1_i64 << 53))), false);
        result(kind, &bound("integer", name, json!(3.0)), false);
        result(kind, &bound("number", name, json!(1_u64 << 53)), true);
    }
    let choice = json!({"name": "o", "type": "choice", "default": "a", "choices": ["a"]});
    result(kind, &info("options", json!([choice])), true);
    result(kind, &option("choice", json!("a")), false);

    let error = |code: Value, data: Value| json!({"code": code, "message": "no", "data": data});
    result("Error", &error(json!(7), json!([])), false);
    result("Error", &error(json!(7.0), json!({"kind": "busy"})), false);
    let elsewhere = json!({"kind": "illegalMove", "index": 0, "move": "", "in": "moves"});
    result("Error", &error(json!(5), elsewhere), false);
    let field = json!({"kind": "invalidParams"});
    result("Error", &error(json!(-32602), field), false);
    let option = json!({"kind": "invalidOption"});
    result("Error", &error(json!(10), option), false);
}

#[test]
fn params() {
    fn there_and_back<T: Serialize + DeserializeOwned>(value: &Value) -> Value {
        // Through text, as in a message.
        serde_json::from_str(&serde_json::to_string(&typed::<T>(value)).unwrap()).unwrap()
    }
    for vector in vectors("params") {
        let value = &vector["value"];
        let again = match vector["type"].as_str().unwrap() {
            "SearchParams" => there_and_back::<SearchParams>(value),
            "LegalMovesParams" => there_and_back::<LegalMovesParams>(value),
            "SetOptionsParams" => there_and_back::<SetOptionsParams>(value),
            "PonderHitParams" => there_and_back::<PonderHitParams>(value),
            "StopParams" => there_and_back::<StopParams>(value),
            kind => panic!("unknown type {kind}"),
        };
        assert_eq!(&again, value);
    }
}

fn betray_to_json(betray: Betray) -> Value {
    let tiers = [(1, betray.first), (2, betray.second)];
    let tiers = tiers.iter().filter(|(_, changes)| *changes);
    tiers.map(|(tier, _)| *tier).collect::<Vec<u8>>().into()
}

fn move_to_json(mv: Move) -> Value {
    match mv {
        Move::Done => json!({"kind": "done"}),
        Move::Drop {
            piece,
            to,
            betray,
            done,
        } => json!({
            "kind": "drop",
            "piece": piece.letter().to_string(),
            "to": to.to_string(),
            "betray": betray_to_json(betray),
            "done": done,
        }),
        Move::Board { from, to, action } => {
            let (action, betray) = match action {
                Action::Move => ("move", Betray::default()),
                Action::Stack(betray) => ("stack", betray),
                Action::Capture => ("capture", Betray::default()),
            };
            json!({
                "kind": "board",
                "from": from.to_string(),
                "to": to.to_string(),
                "action": action,
                "betray": betray_to_json(betray),
            })
        }
    }
}

#[test]
fn moves() {
    for vector in vectors("moves") {
        let text = vector["text"].as_str().unwrap();
        let mv: Option<Move> = text.parse().ok();
        assert_eq!(vector["move"], json!(mv.map(move_to_json)), "{text:?}");
        assert!(mv.is_none_or(|mv| mv.to_string() == text), "{text:?}");
    }
}

#[test]
fn boards() {
    for vector in vectors("boards") {
        let text = vector["text"].as_str().unwrap();
        let board: Option<Board> = text.parse().ok();
        let squares = board.as_ref().map(|board| {
            let towers = board.towers().map(|(square, tower)| {
                let letters: String = tower.iter().map(ToString::to_string).collect();
                (square.to_string(), json!(letters))
            });
            towers.collect::<Map<_, _>>()
        });
        assert_eq!(vector["squares"], json!(squares), "{text:?}");
        assert!(
            board.is_none_or(|board| board.to_string() == text),
            "{text:?}"
        );
    }
}

#[test]
fn a_board_can_be_built() {
    let square: Square = "e4".parse().unwrap();
    let source: Board = "9/9/9/9/9/4(nT)4/9/9/9".parse().unwrap();
    let tower = source.tower(square);
    let mut board = Board::default();
    board.set_tower(square, tower).unwrap();
    assert_eq!(board, source);

    let too_high = [tower, tower].concat();
    assert!(board.set_tower(square, &too_high).is_err());
    assert_eq!(board, source);

    board.set_tower(square, &[]).unwrap();
    assert_eq!(board, Board::default());
}

#[test]
fn moves_and_boards_of_the_conformance_cases() {
    let cases: Vec<Value> = typed(&spec("conformance/cases.json")["cases"]);
    let mut moves = 0;
    for case in &cases {
        for list in [&case["position"]["moves"], &case["result"]["moves"]] {
            for text in typed::<Vec<String>>(list) {
                assert_eq!(text.parse::<Move>().unwrap().to_string(), text);
                moves += 1;
            }
        }
        if let Some(text) = case["position"]["start"]["board"].as_str() {
            assert_eq!(text.parse::<Board>().unwrap().to_string(), text);
        }
    }
    assert!(moves > 1000);
}
