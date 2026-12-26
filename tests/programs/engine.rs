//! The engine of the tests. It knows no rules, and its first argument says how it behaves.

use std::io::{self, Write};
use std::process::{self, Command, Stdio, exit};
use std::thread::{park, sleep};
use std::time::Duration;

use serde_json::{Value, json};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let behaviour = args.first().map_or("well", String::as_str);
    if behaviour == "sleep" {
        return sleep(Duration::from_secs(5));
    }
    let mut running = None;
    let mut lines = io::stdin().lines();
    while let Some(line) = lines.next() {
        let line = line.unwrap();
        let message: Value = serde_json::from_str(&line).unwrap();
        let (id, params) = (&message["id"], &message["params"]);
        match message["method"].as_str().unwrap() {
            "initialize" if behaviour.starts_with("answers nothing") => {
                eprintln!("{}", process::id());
            }
            "initialize" => {
                let helper = match behaviour {
                    "leaves an heir" => Some(start_helper(&[Stdio::null, Stdio::null])),
                    _ if behaviour.ends_with("beside a child") => {
                        Some(start_helper(&[Stdio::inherit, Stdio::inherit]))
                    }
                    _ => None,
                };
                if behaviour == "writes errors" {
                    write_errors();
                }
                answer(id, &info(&args[args.len().min(1)..], helper));
                if behaviour == "reads late" {
                    read_late(lines);
                }
                after_the_handshake(behaviour);
            }
            "ping" | "setOptions" | "ponderHit" => answer(id, &json!({})),
            "search" if behaviour == "crashes" => exit(3),
            "search" if behaviour == "crashes beside a child" => {
                progress(id, 1);
                exit(3);
            }
            "search" if behaviour == "kills itself" => kill_itself(),
            "search" if running.is_some() => refuse(id, 7, "busy"),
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
                match &search {
                    Some(search) if params["discard"] == true => refuse(search, 8, "cancelled"),
                    Some(search) => answer(search, &result()),
                    None => {}
                }
                answer(id, &json!({"stopped": search.is_some()}));
            }
            "quit" if !["stays", "ignores quit"].contains(&behaviour) => {
                if behaviour == "says goodbye" {
                    eprintln!("goodbye");
                }
                return;
            }
            _ => {}
        }
    }
    match behaviour {
        "stays" | "answers nothing and stays" => stay(),
        "answers nothing" => {
            sleep(Duration::from_millis(500));
            eprintln!("ended by itself");
        }
        _ => {}
    }
}

fn info(args: &[String], helper: Option<u32>) -> Value {
    // Where the tests find what they ask for.
    let engine = json!({
        "name": "Test engine",
        "version": process::id().to_string(),
        "author": json!(args).to_string(),
        "url": helper.map_or_else(String::new, |helper| helper.to_string()),
    });
    json!({
        "version": "0.1",
        "engine": engine,
        "rules": [{"format": "advanced", "ruleset": "ligungi-0.26"}],
        "limits": ["timeMs"],
        "features": [],
        "options": [],
    })
}

fn result() -> Value {
    json!({"move": "P*e3", "lines": [{"moves": ["P*e3", "P*e7"]}]})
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
        "ends early" | "leaves an heir" | "ends beside a child" => exit(0),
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

/// Starts a program that gets the standard output, and these for its standard input and standard
/// error, and ends by itself after a while.
fn start_helper([input, errors]: &[fn() -> Stdio; 2]) -> u32 {
    let helper = Command::new(std::env::current_exe().unwrap())
        .arg("sleep")
        .stdin(input())
        .stderr(errors())
        .spawn();
    helper.unwrap().id()
}

fn kill_itself() -> ! {
    let kill = format!("kill -9 {}", process::id());
    let _ = Command::new("sh").args(["-c", &kill]).status();
    stay();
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

fn refuse(id: &Value, code: i64, kind: &str) {
    let error = json!({"code": code, "message": kind, "data": {"kind": kind}});
    say(&json!({"jsonrpc": "2.0", "id": id, "error": error}));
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
