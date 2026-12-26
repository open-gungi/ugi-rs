//! The params, results and errors of the protocol, generated from its schema.
//!
//! The sections that they name are those of the protocol's text. A field that is `None` is left
//! out of the message. Moves are text here; [`Move`](crate::Move) reads and writes them.

use std::fmt;

pub use crate::generated::*;

impl ClientInfo {
    /// A client with a name and no version.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: None,
        }
    }
}

impl Rules {
    /// A format and a ruleset: its name, or [`RulesetSettings`].
    pub fn new(format: Format, ruleset: impl Into<Ruleset>) -> Self {
        Self {
            format,
            ruleset: ruleset.into(),
        }
    }
}

impl From<&str> for Ruleset {
    fn from(name: &str) -> Self {
        Self::String(name.to_owned())
    }
}

impl Position {
    /// The position after these moves from the format's own start.
    pub fn new(moves: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            start: None,
            moves: moves.into_iter().map(Into::into).collect(),
        }
    }
}

impl SearchParams {
    /// A search with what each search needs. The rest is `None`, and can be set as in
    /// `SearchParams { seed: Some(7), ..SearchParams::new(rules, position, limits) }`.
    #[must_use]
    pub fn new(rules: Rules, position: Position, limits: Limits) -> Self {
        Self {
            rules,
            position,
            limits,
            game: None,
            progress: None,
            lines: None,
            only: None,
            seed: None,
            ponder: None,
        }
    }
}

impl From<&str> for OptionValue {
    fn from(text: &str) -> Self {
        Self::String(text.to_owned())
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.data.kind)
    }
}

impl std::error::Error for EngineError {}
