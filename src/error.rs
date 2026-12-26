use std::ffi::OsString;
use std::process::ExitStatus;
use std::sync::Arc;
use std::{fmt, io};

use crate::types::EngineError;

/// Why a call failed.
///
/// After [`Engine`](Self::Engine), [`Invalid`](Self::Invalid), [`TooLong`](Self::TooLong) and
/// [`Timeout`](Self::Timeout) the session goes on. The others are its end, and every later call
/// fails with the same one.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Error {
    /// The engine answered with an error.
    Engine(Box<EngineError>),
    /// The engine broke the rules of the protocol.
    Broken {
        /// Which rule.
        reason: String,
        /// The start of the line that broke it.
        line: String,
    },
    /// The engine ended by itself.
    Ended {
        /// How its program ended. `None` if the session did not start it, or had to kill it.
        status: Option<ExitStatus>,
    },
    /// The program closed the session.
    Closed,
    /// The time limit of the call passed.
    Timeout,
    /// The params do not fit the protocol, and were not sent. That is a mistake of the program.
    Invalid {
        /// Which of them, and why.
        reason: String,
    },
    /// The message would be longer than 1 MiB, and was not sent.
    TooLong {
        /// Its length.
        bytes: usize,
    },
    /// The engine's program could not be started.
    Start {
        /// The program.
        program: OsString,
        /// What the operating system said.
        source: Arc<io::Error>,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Engine(error) => write!(f, "the engine refused: {error}"),
            Self::Broken { reason, line } => {
                write!(f, "the engine broke the protocol: {reason}, in {line:?}")
            }
            Self::Ended { status: None } => write!(f, "the engine ended"),
            Self::Ended {
                status: Some(status),
            } => write!(f, "the engine ended with {status}"),
            Self::Closed => write!(f, "the session is closed"),
            Self::Timeout => write!(f, "the engine took too long"),
            Self::Invalid { reason } => write!(f, "not sent, since {reason}"),
            Self::TooLong { bytes } => {
                write!(
                    f,
                    "a message of {bytes} bytes is too long, and was not sent"
                )
            }
            Self::Start { program, .. } => {
                write!(f, "cannot start {}", program.to_string_lossy())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Start { source, .. } => Some(source.as_ref()),
            _ => None,
        }
    }
}
