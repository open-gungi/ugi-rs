//! Section 3.3 of `client.md`: an engine that is a program.

use std::collections::HashMap;
use std::env::{consts, current_exe};
use std::ffi::OsString;
use std::io::{self, Write};
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use ugi_client::types::{
    ClientInfo, ErrorKind, Format, Limits, OptionValue, Position, Rules, SearchParams, SearchResult,
};
use ugi_client::{Connecting, Error, Progress, Search, Session};

/// Cargo builds the examples for the tests, but does not say where they are: in a folder somewhere
/// above that of the tests. How far above depends on the version of cargo.
fn example(name: &str) -> PathBuf {
    let file = Path::new("examples").join(format!("{name}{}", consts::EXE_SUFFIX));
    current_exe()
        .unwrap()
        .ancestors()
        .map(|folder| folder.join(&file))
        .find(|program| program.exists())
        .unwrap_or_else(|| panic!("`cargo build --examples` makes {}", file.display()))
}

fn engine(behaviour: &str) -> Command {
    let mut command = Command::new(example("test-engine"));
    command.arg(behaviour);
    command
}

fn start(command: Command, stderr: impl Write + Send + 'static) -> Connecting {
    Session::start(command, ClientInfo::new("Test"), stderr)
}

fn open(behaviour: &str) -> Session {
    start(engine(behaviour), io::stderr()).wait().unwrap()
}

fn search(session: &Session, limits: Limits) -> Search {
    let rules = Rules::new(Format::Advanced, "ligungi-0.26");
    session.search(&SearchParams::new(
        rules,
        Position::new(["M*e1", "M*e9"]),
        limits,
    ))
}

fn shallow() -> Limits {
    Limits {
        depth: NonZeroU64::new(1),
        ..Limits::default()
    }
}

fn nodes(progress: Progress) -> Vec<u64> {
    let stats = progress.filter_map(|progress| progress.stats);
    stats.filter_map(|stats| stats.nodes).collect()
}

fn assert_result(result: &SearchResult) {
    assert_eq!(result.move_, "P*e3");
}

/// The process that an engine names in its answer to `initialize`.
fn process(session: &Session) -> String {
    session.info().engine.version.clone().unwrap()
}

/// The process of the program that an engine has started.
fn helper(session: &Session) -> String {
    session.info().engine.url.clone().unwrap()
}

/// Whether the process is there, also if it has ended and nobody has asked how.
fn is_there(process: &str) -> bool {
    if cfg!(windows) {
        let filter = format!("PID eq {process}");
        let list = Command::new("tasklist")
            .args(["/NH", "/FI", &filter])
            .output()
            .unwrap();
        String::from_utf8_lossy(&list.stdout).contains(process)
    } else {
        let ask = format!("kill -0 {process} 2>&1");
        Command::new("sh")
            .args(["-c", &ask])
            .output()
            .unwrap()
            .status
            .success()
    }
}

fn wait_until_gone(process: &str) {
    while is_there(process) {
        thread::sleep(Duration::from_millis(10));
    }
}

fn within(limit: u64, work: impl FnOnce() + Send + 'static) {
    let (sender, done) = mpsc::channel();
    let worker = thread::spawn(move || {
        work();
        let _ = sender.send(());
    });
    let end = done.recv_timeout(Duration::from_secs(limit));
    assert_ne!(
        end,
        Err(mpsc::RecvTimeoutError::Timeout),
        "not done within {limit} seconds"
    );
    worker.join().unwrap();
}

#[test]
fn p1_a_whole_session() {
    within(10, || {
        let session = open("well");
        assert_eq!(session.info().engine.name, "Test engine");
        session.ping().wait().unwrap();
        let forever = Limits {
            infinite: Some(true),
            ..Limits::default()
        };
        let search = search(&session, forever);
        let mut progress = search.progress();
        assert_eq!(progress.next().unwrap().stats.unwrap().nodes, Some(1));
        assert_eq!(progress.next().unwrap().stats.unwrap().nodes, Some(2));
        assert!(!search.is_finished());
        assert!(search.stop().wait().unwrap().stopped);
        assert_result(&search.wait().unwrap());
        assert!(progress.next().is_none());

        let status = session.close().wait().unwrap().unwrap();
        assert_eq!(status.code(), Some(0));
        assert!(!is_there(&process(&session)));
    });
}

#[derive(Clone, Default)]
struct Text(Arc<Mutex<Vec<u8>>>);

impl Text {
    fn read(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

impl Write for Text {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn p2_much_on_standard_error() {
    within(10, || {
        let text = Text::default();
        let session = start(engine("writes errors"), text.clone()).wait().unwrap();
        session.close().wait().unwrap();
        let text = text.0.lock().unwrap();
        assert_eq!(text.len(), 10 << 20);
        assert!(text.iter().all(|&byte| byte == b'e'));
    });
}

/// Neither an error nor a panic in there may keep the engine waiting, or the session.
#[test]
fn p2_a_panic_over_the_standard_error() {
    struct Panics;
    impl Write for Panics {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            panic!("the program has a fault, and this test expects it");
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    within(10, || {
        let session = start(engine("writes errors"), Panics).wait().unwrap();
        session.ping().wait().unwrap();
        assert_eq!(session.close().wait().unwrap().unwrap().code(), Some(0));
    });
}

/// What the engine wrote before it ended is still read, also by a program that takes its time.
#[test]
fn p2_the_last_words_on_standard_error() {
    struct Slow(Text);
    impl Write for Slow {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            thread::sleep(Duration::from_millis(300));
            self.0.write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    within(10, || {
        let text = Text::default();
        let slow = Slow(text.clone());
        let session = start(engine("says goodbye"), slow).wait().unwrap();
        session.close().wait().unwrap();
        assert_eq!(text.read().trim_end(), "goodbye");
    });
}

#[test]
fn p2_nobody_wants_the_standard_error() {
    struct Full;
    impl Write for Full {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::StorageFull.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    within(10, || {
        let session = start(engine("writes errors"), Full).wait().unwrap();
        session.ping().wait().unwrap();
    });
}

#[test]
fn p3_a_flood_of_progress() {
    within(10, || {
        let session = open("floods");
        let search = search(&session, shallow());
        assert_result(&search.wait().unwrap());
        assert_eq!(
            search.progress().last().unwrap().stats.unwrap().nodes,
            Some(20_000)
        );
    });
}

#[test]
fn p4_both_write_at_once() {
    within(10, || {
        let session = open("is busy writing");
        let long = OptionValue::String("a".repeat(900 << 10));
        session
            .set_options(HashMap::from([("book".to_owned(), long)]))
            .wait()
            .unwrap();
    });
}

#[test]
fn p5_a_crash() {
    within(10, || {
        let session = open("crashes");
        let error = search(&session, shallow()).wait().unwrap_err();
        assert_eq!(code_at_the_end(&error), Some(3), "{error}");
        let next = session.ping();
        assert!(next.is_finished());
        assert_eq!(code_at_the_end(&next.wait().unwrap_err()), Some(3));
    });
}

fn code_at_the_end(error: &Error) -> Option<i32> {
    match error {
        Error::Ended { status } => status.unwrap().code(),
        _ => panic!("the session should have ended, not failed with: {error}"),
    }
}

#[test]
fn p6_an_engine_that_stays() {
    within(10, || {
        let session = open("stays");
        within_five_seconds(&session);
    });
}

#[test]
fn p6_an_engine_that_talks_nonsense_and_stays() {
    within(10, || {
        let session = open("talks nonsense");
        while !matches!(session.ping().wait(), Err(Error::Broken { .. })) {}
        within_five_seconds(&session);
    });
}

/// It can say all it wants to say, and then ends as it should.
#[test]
fn an_engine_that_talks_nonsense_and_goes_on() {
    within(10, || {
        let session = open("talks nonsense and goes on");
        while !matches!(session.ping().wait(), Err(Error::Broken { .. })) {}
        let status = session.close().wait().unwrap().unwrap();
        assert_eq!(status.code(), Some(0));
    });
}

/// Closes a session whose engine has to be killed.
fn within_five_seconds(session: &Session) {
    let begin = Instant::now();
    assert_eq!(session.close().wait().unwrap(), None);
    assert!(begin.elapsed() < Duration::from_secs(5));
    assert!(!is_there(&process(session)));
}

#[test]
fn p7_arguments() {
    within(10, || {
        let args = ["a b", "\"", "*", "$HOME", ""];
        let mut command = engine("well");
        command.args(args);
        let session = start(command, io::stderr()).wait().unwrap();
        let arrived = session.info().engine.author.clone().unwrap();
        assert_eq!(arrived, serde_json::json!(args).to_string());
    });
}

#[test]
fn p8_no_such_program() {
    within(10, || {
        let start = start(Command::new("no-such-engine"), io::stderr());
        assert!(start.is_finished());
        let error = start.wait().unwrap_err();
        assert!(matches!(error, Error::Start { .. }));
        assert!(error.to_string().contains("no-such-engine"), "{error}");
    });
}

/// Also under names that Windows takes for the same file.
#[cfg(windows)]
#[test]
fn a_batch_file() {
    let folder = std::env::temp_dir().join(format!("ugi-client-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("engine.bat"), "@echo a shell has run this\r\n").unwrap();
    for name in ["engine.bat", "ENGINE.BAT", "engine.bat.", "engine.bat "] {
        let start = start(Command::new(folder.join(name)), io::stderr());
        let error = start.wait().unwrap_err();
        assert!(matches!(error, Error::Start { .. }), "{name:?}: {error}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn p9_many_threads() {
    within(10, || {
        let session = open("well");
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let pings: Vec<_> = (0..100).map(|_| session.ping()).collect();
                    for ping in pings {
                        ping.wait().unwrap();
                    }
                });
            }
        });
    });
}

#[test]
fn p10_a_result_and_the_end() {
    within(10, || {
        let session = open("answers and ends");
        let search = search(&session, shallow());
        assert_result(&search.wait().unwrap());
        let error = session.ping().wait().unwrap_err();
        assert_eq!(code_at_the_end(&error), Some(0));
    });
}

#[test]
fn p11_an_engine_that_reads_nothing() {
    within(10, || {
        let session = open("is deaf");
        let long = OptionValue::String("a".repeat(10 << 10));
        let options = HashMap::from([("book".to_owned(), long)]);
        let calls: Vec<_> = (0..200)
            .map(|_| session.set_options(options.clone()))
            .collect();
        within_five_seconds(&session);
        assert!(
            calls
                .iter()
                .all(|call| matches!(call.wait(), Err(Error::Closed)))
        );
    });
}

#[test]
fn p12_two_at_once() {
    within(10, || {
        let (first, second) = (open("well"), open("well"));
        let status = first.close().wait().unwrap().unwrap();
        assert_eq!(status.code(), Some(0));
        second.ping().wait().unwrap();
    });
}

#[test]
fn p13_an_engine_that_has_ended() {
    within(10, || {
        let session = open("ends early");
        wait_until_gone(&process(&session));
        let error = session.ping().wait().unwrap_err();
        assert_eq!(code_at_the_end(&error), Some(0));
    });
}

/// Another process has the engine's standard output, so that only writing shows that it is gone.
#[test]
fn p13_an_engine_that_has_ended_unseen() {
    within(10, || {
        let session = open("leaves an heir");
        let error = session.ping().wait().unwrap_err();
        assert_eq!(code_at_the_end(&error), Some(0));
        wait_until_gone(&helper(&session));
    });
}

#[test]
fn p14_an_engine_that_ignores_quit() {
    within(10, || {
        let session = open("ignores quit");
        let status = session.close().wait().unwrap().unwrap();
        assert_eq!(status.code(), Some(0));
    });
}

#[test]
fn p15_a_session_that_goes_away() {
    within(10, || {
        let session = open("well");
        let process = process(&session);
        assert!(is_there(&process));
        drop(session);
        assert!(!is_there(&process));
    });
}

/// 200 searches, each with a message of more than 10 KiB.
fn search_much(session: &Session) -> Vec<Search> {
    let rules = Rules::new(Format::Advanced, "ligungi-0.26");
    let mut params = SearchParams::new(rules, Position::new(["M*e1", "M*e9"]), shallow());
    params.game = Some("a".repeat(10 << 10));
    let search = |seed| {
        params.seed = Some(seed);
        session.search(&params)
    };
    (1..=200).map(search).collect()
}

#[test]
fn p16_quit_overtakes_nothing() {
    within(10, || {
        let session = open("reads late");
        let _searches = search_much(&session);
        let status = session.close().wait().unwrap().unwrap();
        assert_eq!(status.code(), Some(0));
    });
}

#[test]
fn p17_an_engine_that_never_reads_again() {
    within(10, || {
        let session = open("is deaf");
        let searches = search_much(&session);
        let begin = Instant::now();
        assert_eq!(session.close().wait().unwrap(), None);
        let time = begin.elapsed().as_millis();
        assert!((1900..=5000).contains(&time), "after {time} ms");
        assert!(!is_there(&process(&session)));
        for search in searches {
            assert!(matches!(search.wait(), Err(Error::Closed)));
        }
    });
}

#[test]
fn p18_a_crash_while_a_child_holds_the_pipes() {
    within(10, || {
        let session = open("crashes beside a child");
        let begin = Instant::now();
        let search = search(&session, shallow());
        let error = search.wait().unwrap_err();
        let time = begin.elapsed();
        assert_eq!(code_at_the_end(&error), Some(3));
        assert!(time < Duration::from_secs(2), "after {time:?}");
        assert_eq!(nodes(search.progress()), [1]);
        assert!(is_there(&helper(&session)));
        wait_until_gone(&helper(&session));
    });
}

/// The same while no call is open. The next one shows it.
#[test]
fn an_end_while_a_child_holds_the_pipes() {
    within(10, || {
        let session = open("ends beside a child");
        thread::sleep(Duration::from_millis(100));
        let begin = Instant::now();
        let error = session.ping().wait().unwrap_err();
        let time = begin.elapsed();
        assert_eq!(code_at_the_end(&error), Some(0));
        assert!(time < Duration::from_secs(2), "after {time:?}");
        let begin = Instant::now();
        assert_eq!(session.close().wait().unwrap().unwrap().code(), Some(0));
        assert!(begin.elapsed() < Duration::from_secs(1));
        wait_until_gone(&helper(&session));
    });
}

#[cfg(unix)]
#[test]
fn p19_an_end_by_a_signal() {
    use std::os::unix::process::ExitStatusExt;
    within(10, || {
        let session = open("kills itself");
        let error = search(&session, shallow()).wait().unwrap_err();
        let Error::Ended { status } = error else {
            panic!("the session should have ended, not failed with: {error}");
        };
        assert_eq!(status.unwrap().signal(), Some(9));
        assert_eq!(session.close().wait().unwrap(), status);
    });
}

#[test]
fn p20_a_search_that_is_let_go() {
    within(10, || {
        let session = open("well");
        let forever = Limits {
            infinite: Some(true),
            ..Limits::default()
        };
        let first = search(&session, forever);
        assert!(first.progress().next().is_some());
        let busy = search(&session, shallow()).wait().unwrap_err();
        assert!(matches!(busy, Error::Engine(error) if error.data.kind == ErrorKind::Busy));
        drop(first);
        assert_result(&search(&session, shallow()).wait().unwrap());
    });
}

/// The call fails at once. The engine has its two seconds all the same.
#[test]
fn a_time_limit_on_the_handshake() {
    for (behaviour, ends_by_itself) in [
        ("answers nothing", true),
        ("answers nothing and stays", false),
    ] {
        within(10, move || {
            let text = Text::default();
            let connecting = start(engine(behaviour), text.clone());
            let process = first_line(&text);
            let begin = Instant::now();
            let error = connecting
                .wait_timeout(Duration::from_millis(50))
                .unwrap_err();
            let time = begin.elapsed();
            assert!(matches!(error, Error::Timeout), "{error}");
            assert!(time < Duration::from_millis(1500), "after {time:?}");
            assert!(is_there(&process));
            wait_until_gone(&process);
            thread::sleep(Duration::from_millis(100));
            assert_eq!(text.read().contains("ended by itself"), ends_by_itself);
        });
    }
}

#[test]
fn a_start_that_nobody_waits_for() {
    within(10, || {
        let text = Text::default();
        let connecting = start(engine("answers nothing and stays"), text.clone());
        let process = first_line(&text);
        let begin = Instant::now();
        drop(connecting);
        assert!(begin.elapsed() < Duration::from_millis(1500));
        wait_until_gone(&process);
    });
}

fn first_line(text: &Text) -> String {
    loop {
        if let Some((line, _)) = text.read().split_once('\n') {
            return line.trim().to_owned();
        }
        thread::sleep(Duration::from_millis(5));
    }
}

/// The example is the one in the README, and runs.
#[test]
fn the_example() {
    let source = include_str!("../../examples/ask.rs");
    let readme = include_str!("../../README.md");
    assert!(readme.contains(&format!("```rust\n{source}```\n")));

    let output = Command::new(example("ask"))
        .arg(example("test-engine"))
        .output()
        .unwrap();
    let expected = [
        "Test engine is ready",
        "it expects P*e3",
        "it expects P*e3",
        "it plays P*e3",
    ];
    let output = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.lines().collect::<Vec<_>>(), expected);
}

/// The README is also read where the files of the repository are not.
#[test]
fn the_links_of_the_readme() {
    let readme = include_str!("../../README.md");
    let links: Vec<_> = readme.split("](").skip(1).collect();
    assert!(!links.is_empty());
    for link in links {
        assert!(
            link.starts_with("https://github.com/open-gungi/"),
            "{link:.60}"
        );
    }
}

/// Without an engine it says what it needs.
#[test]
fn the_example_without_an_engine() {
    let no_args: [OsString; 0] = [];
    let output = Command::new(example("ask")).args(no_args).output().unwrap();
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .starts_with("usage")
    );
}
