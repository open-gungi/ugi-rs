//! The engine of the tests. It knows no rules, and its first argument says how it behaves.

use std::io::{self, Write};
use std::process::{Command, Stdio, exit, id};
use std::thread::{park, sleep};
use std::time::Duration;

use serde_json::{Value, json};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let behaviour = args.first().map_or("well", String::as_str);
    if behaviour == "sleep" {
        return sleep(Duration::from_secs(4));
    }
    let mut running = None;
    let mut lines = io::stdin().lines();
    while let Some(line) = lines.next() {
        let line = line.unwrap();
        let message: Value = serde_json::from_str(&line).unwrap();
        let (id, params) = (&message["id"], &message["params"]);
        match message["method"].as_str().unwrap() {
            "initialize" => {
                if behaviour == "writes errors" {
                    write_errors();
                }
                let mut process = id_of_process();
                if behaviour == "leaves an heir" {
                    process = leave_heir();
                }
                answer(id, &info(&args[args.len().min(1)..], &process));
                if behaviour == "reads late" {
                    read_late(lines);
                }
                after_the_handshake(behaviour);
            }
            "ping" | "setOptions" | "ponderHit" => answer(id, &json!({})),
            "search" if behaviour == "crashes" => exit(3),
            "search" => {
                let count = if behaviour == "floods" { 20_000 } else { 2 };
                for nodes in 1..=count {
                    progress(id, nodes);
                }
                if params["limits"]["infinite"] == true {
                    running = Some(id.clone());
                } else {
                    answer(id, &result());
                }
                if behaviour == "answers and ends" {
                    exit(0);
                }
            }
            "stop" => {
                let search = running.take_if(|search| *search == params["search"]);
                if let Some(search) = &search {
                    answer(search, &result());
                }
                answer(id, &json!({"stopped": search.is_some()}));
            }
            "quit" if !["stays", "ignores quit"].contains(&behaviour) => return,
            _ => {}
        }
    }
    if behaviour == "stays" {
        stay();
    }
}

fn info(args: &[String], process: &str) -> Value {
    json!({
        "version": "0.1",
        // Where the tests find what they ask for.
        "engine": {"name": "Test engine", "author": json!(args).to_string(), "version": process},
        "rules": [{"format": "advanced", "ruleset": "ligungi-0.26"}],
        "limits": ["timeMs"],
        "features": [],
        "options": [],
    })
}

fn result() -> Value {
    json!({"move": "P*e3", "lines": [{"moves": ["P*e3", "P*e7"]}]})
}

fn id_of_process() -> String {
    id().to_string()
}

fn after_the_handshake(behaviour: &str) {
    match behaviour {
        "is busy writing" => {
            write_padding();
            sleep(Duration::from_millis(300));
        }
        "talks nonsense" => {
            say(&json!("nonsense"));
            stay();
        }
        "talks nonsense and goes on" => {
            say(&json!("nonsense"));
            write_padding();
        }
        "is deaf" => stay(),
        "ends early" | "leaves an heir" => exit(0),
        _ => {}
    }
}

/// Reads nothing for a while, and then all: 200 searches in their order, `quit`, and nothing else?
fn read_late(lines: io::Lines<io::StdinLock<'_>>) -> ! {
    sleep(Duration::from_millis(300));
    let mut expected: Vec<_> = (1..=200)
        .map(|seed| (json!("search"), json!(seed)))
        .collect();
    expected.push((json!("quit"), Value::Null));
    let read: Vec<_> = lines
        .map(|line| serde_json::from_str::<Value>(&line.unwrap()).unwrap())
        .map(|message| (message["method"].clone(), message["params"]["seed"].clone()))
        .collect();
    exit(i32::from(read != expected));
}

/// 1 MiB that says nothing.
fn write_padding() {
    let params = json!({"a": "a".repeat(1 << 16)});
    let line = json!({"jsonrpc": "2.0", "method": "x-pad", "params": params});
    for _ in 0..16 {
        say(&line);
    }
}

/// 10 MiB.
fn write_errors() {
    let line = [b'e'; 1024];
    for _ in 0..10 * 1024 {
        io::stderr().write_all(&line).unwrap();
    }
}

/// Starts a process that keeps the standard output open for a while.
fn leave_heir() -> String {
    let heir = Command::new(std::env::current_exe().unwrap())
        .arg("sleep")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    heir.unwrap().id().to_string()
}

fn stay() -> ! {
    loop {
        park();
    }
}

fn progress(search: &Value, nodes: u32) {
    let line = json!({"moves": ["P*e3"]});
    let params = json!({"search": search, "lines": [line], "stats": {"nodes": nodes}});
    say(&json!({"jsonrpc": "2.0", "method": "progress", "params": params}));
}

fn answer(id: &Value, result: &Value) {
    say(&json!({"jsonrpc": "2.0", "id": id, "result": result}));
}

fn say(message: &Value) {
    // `println!` would end with an error of its own if the client is gone.
    let mut output = io::stdout().lock();
    if writeln!(output, "{message}")
        .and_then(|()| output.flush())
        .is_err()
    {
        exit(1);
    }
}
