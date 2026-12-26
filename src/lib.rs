#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs, missing_debug_implementations, unreachable_pub)]

mod call;
mod check;
mod connection;
mod error;
#[allow(
    dead_code,
    missing_docs,
    unreachable_pub,
    clippy::all,
    clippy::pedantic
)]
mod generated;
mod notation;
mod search;
mod session;
pub mod types;

pub use call::{Pending, Progress};
pub use error::Error;
pub use notation::{Action, Betray, Board, Move, NotationError, Piece, PieceKind, Square};
pub use search::Search;
pub use session::{Connecting, Session};
