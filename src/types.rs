//! The params, results and errors of the protocol, generated from its schema.
//!
//! The sections that they name are those of the [protocol's text][ugi]. A field that is `None` is
//! left out of the message. Moves are text here; [`Move`](crate::Move) reads and writes them.
//!
//! A later version of the protocol may add fields and values. Results and errors are therefore only
//! to be read: outside of this crate they cannot be built, and a `match` needs a last arm. Params
//! can be built, best from what is there, so that a new field does no harm:
//!
//! ```
//! use ugi_client::types::*;
//!
//! let rules = Rules::new(Format::Advanced, "ligungi-0.26");
//! let limits = Limits { infinite: Some(true), ..Limits::default() };
//! let mut params = SearchParams::new(rules, Position::new(["M*e1", "M*e9"]), limits);
//! params.seed = Some(7);
//! ```
//!
//! ```compile_fail
//! let result = ugi_client::types::StopResult { stopped: true };
//! ```
//!
//! [ugi]: https://github.com/open-gungi/ugi/blob/main/ugi.md

use std::fmt;

pub use crate::generated::{
    ClientInfo, Clock, Color, Drafting, EngineError, EngineInfo, EngineOption, ErrorData,
    ErrorKind, Format, Hand, Hands, InitializeResult, LegalMovesResult, Limits, Line, OptionBound,
    OptionValue, PlayerClock, Position, ProgressParams, Rules, Ruleset, RulesetSettings,
    RulesetSettingsBetrayal, RulesetSettingsDraftDone, RulesetSettingsDraftEnd,
    RulesetSettingsFirstMove, Score, SearchParams, SearchResult, Start, Stats, Status,
    StatusReason, StopResult, SupportedRules,
};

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

#[cfg(test)]
mod tests {
    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use serde_json::Value;

    use crate::generated::{
        LegalMovesParams, PonderHitParams, SearchParams, SetOptionsParams, StopParams,
    };

    /// The list `params` of `spec/client/vectors.json`.
    #[test]
    fn params() {
        fn there_and_back<T: Serialize + DeserializeOwned>(value: &Value) -> Value {
            let params: T = serde_json::from_value(value.clone()).unwrap();
            // Through text, as in a message.
            serde_json::from_str(&serde_json::to_string(&params).unwrap()).unwrap()
        }
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/spec/client/vectors.json");
        let file: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let vectors = file["params"].as_array().unwrap();
        assert!(!vectors.is_empty());
        for vector in vectors {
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
}
