use std::collections::HashMap;
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Read, Write};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::time::Duration;

use crate::call::Pending;
use crate::connection::Connection;
use crate::error::Error;
use crate::generated::{InitializeParams, LegalMovesParams, SetOptionsParams};
use crate::search::Search;
use crate::types::{
    ClientInfo, InitializeResult, LegalMovesResult, OptionValue, Position, Rules, SearchParams,
};

/// The versions of the protocol that this library speaks.
pub(crate) const VERSIONS: &[&str] = &["0.1"];

/// A session with an engine.
///
/// Every method sends its message and returns at once with something to wait for. Several threads
/// may use a session at the same time. Dropping it closes it, and waits until the engine has
/// ended: at most two seconds, then it is killed. What the engine itself has started is not.
#[derive(Debug)]
pub struct Session {
    engine: Engine,
    info: InitializeResult,
}

/// The connection to an engine, which ends with it.
struct Engine {
    connection: Arc<Connection>,
    /// Whether dropping it waits for the end of the engine.
    waits: bool,
}

impl Drop for Engine {
    fn drop(&mut self) {
        let closed = self.connection.close();
        if self.waits {
            let _ = closed.wait();
        }
    }
}

impl fmt::Debug for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Engine").finish_non_exhaustive()
    }
}

impl Session {
    /// Starts an engine and begins a session with it.
    ///
    /// The command may set anything but the standard streams, which are those of the protocol. It
    /// is never run by a shell. On Windows, where only a shell can run a batch file, that is an
    /// error.
    ///
    /// What the engine writes to its standard error goes to `stderr`, from a thread of its own:
    /// [`std::io::sink()`] throws it away, [`std::io::stderr()`] passes it on. If `stderr` returns
    /// an error or panics, it is dropped and gets nothing more. The session goes on: what the
    /// engine writes there from then on is read and thrown away.
    ///
    /// # Panics
    ///
    /// If the operating system cannot start a thread.
    pub fn start(
        mut command: Command,
        client: ClientInfo,
        stderr: impl Write + Send + 'static,
    ) -> Connecting {
        let child = if cfg!(windows) && is_batch_file(command.get_program()) {
            Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a batch file is run by a shell, which could take its arguments for commands",
            ))
        } else {
            command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
        };
        Connecting(match child {
            Ok(child) => Ok(initialize(Connection::over_child(child, stderr), client)),
            Err(error) => Err(Error::Start {
                program: command.get_program().to_owned(),
                source: Arc::new(error),
            }),
        })
    }

    /// Begins a session over streams that somebody else has opened: `input` is what the engine
    /// writes, `output` what it reads. Dropping `output` has to close it for the engine.
    ///
    /// # Panics
    ///
    /// If the operating system cannot start a thread.
    pub fn connect(
        input: impl Read + Send + 'static,
        output: impl Write + Send + 'static,
        client: ClientInfo,
    ) -> Connecting {
        Connecting(Ok(initialize(
            Connection::over_streams(input, output),
            client,
        )))
    }

    fn new(mut engine: Engine, info: InitializeResult) -> Self {
        engine.waits = true;
        Self { engine, info }
    }

    /// What the engine said about itself.
    #[must_use]
    pub fn info(&self) -> &InitializeResult {
        &self.info
    }

    /// Asks whether the engine is alive.
    pub fn ping(&self) -> Pending<()> {
        self.request("ping", &())
    }

    /// Sets options of the engine, all of them or, if one is refused, none.
    pub fn set_options(&self, options: HashMap<String, OptionValue>) -> Pending<()> {
        self.request("setOptions", &SetOptionsParams { options })
    }

    /// Asks for the legal moves in a position, who is to move, and whether the game is over.
    pub fn legal_moves(&self, rules: &Rules, position: &Position) -> Pending<LegalMovesResult> {
        let params = LegalMovesParams {
            rules: rules.clone(),
            position: position.clone(),
        };
        self.request("legalMoves", &params)
    }

    /// Asks what the engine would play.
    #[must_use = "dropping a search stops it"]
    pub fn search(&self, params: &SearchParams) -> Search {
        Search::start(Arc::clone(&self.engine.connection), params)
    }

    /// Ends the session, and the engine: it is told to quit, and killed if it has not ended two
    /// seconds later. Calls that are open fail with [`Error::Closed`].
    ///
    /// The answer is how the engine's program ended, with its exit code. It is `None` if the engine
    /// had to be killed, and if the session did not start it.
    pub fn close(&self) -> Pending<Option<ExitStatus>> {
        Pending::new(self.engine.connection.close())
    }

    fn request<T>(&self, method: &'static str, params: &impl serde::Serialize) -> Pending<T>
    where
        T: crate::check::FromEngine + Clone + Send + 'static,
    {
        let (_, call) = self.engine.connection.request(method, params);
        Pending::new(call)
    }
}

/// Whether Windows takes this for the name of a batch file. It does not look at the case of the
/// letters, nor at dots and blanks at the end.
fn is_batch_file(program: &OsStr) -> bool {
    let name = program.to_string_lossy().to_lowercase();
    let name = name.trim_end_matches(['.', ' ']);
    [".bat", ".cmd"].iter().any(|end| name.ends_with(end))
}

fn initialize(
    connection: Arc<Connection>,
    client: ClientInfo,
) -> (Engine, Pending<InitializeResult>) {
    let params = InitializeParams {
        versions: VERSIONS.iter().map(ToString::to_string).collect(),
        client,
    };
    let (_, call) = connection.request("initialize", &params);
    let engine = Engine {
        connection,
        waits: false,
    };
    (engine, Pending::new(call))
}

/// A session that begins: the engine has yet to say what it is.
///
/// If that fails, or if this is dropped, the engine is ended as by [`Session::close`], but nobody
/// waits for it: it still has its two seconds. If the program itself ends before that, an engine
/// that does not end by itself is left behind.
#[derive(Debug)]
#[must_use = "dropping it ends the engine"]
pub struct Connecting(Result<(Engine, Pending<InitializeResult>), Error>);

impl Connecting {
    /// Waits for the session.
    ///
    /// # Errors
    ///
    /// If the program could not be started, the engine refused, or the session ended.
    pub fn wait(self) -> Result<Session, Error> {
        let (engine, answer) = self.0?;
        answer.wait().map(|info| Session::new(engine, info))
    }

    /// Waits for the session until this time limit, counted from now and not from the start.
    ///
    /// # Errors
    ///
    /// As [`wait`](Self::wait), and [`Error::Timeout`] as soon as the limit passes.
    pub fn wait_timeout(self, limit: Duration) -> Result<Session, Error> {
        let (engine, answer) = self.0?;
        let info = answer.wait_timeout(limit);
        info.map(|info| Session::new(engine, info))
    }

    /// Whether the engine has answered, or the start has failed.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.0
            .as_ref()
            .map_or(true, |(_, answer)| answer.is_finished())
    }
}

#[cfg(test)]
mod tests {
    use super::is_batch_file;

    #[test]
    fn batch_files() {
        for name in [
            "x.bat",
            "x.cmd",
            r"C:\a b\X.BAT",
            "x.Cmd",
            "x.bat.",
            "x.bat ",
            "x.cmd. . ",
        ] {
            assert!(is_batch_file(name.as_ref()), "{name:?}");
        }
        for name in [
            "x",
            "x.exe",
            "bat",
            "x.bat.exe",
            r"C:\x.bat\engine",
            "x.bats",
            "",
        ] {
            assert!(!is_batch_file(name.as_ref()), "{name:?}");
        }
    }
}
