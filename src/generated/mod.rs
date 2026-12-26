// Generated from spec/ugi.types.schema.json with cargo-typify 0.6.2: do not edit.
// `nix run .#generate`, or tools/generate.sh, makes it again.

#![allow(clippy::redundant_closure_call)]
#![allow(clippy::needless_lifetimes)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::clone_on_copy)]

#[doc = r" Error types."]
pub mod error {
    #[doc = r" Error from a `TryFrom` or `FromStr` implementation."]
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
#[doc = "What the client says about itself."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct ClientInfo {
    pub name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "The clocks of both players."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    pub black: PlayerClock,
    pub white: PlayerClock,
}
#[doc = "A player."]
#[doc = r""]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum Color {
    #[serde(rename = "white")]
    White,
    #[serde(rename = "black")]
    Black,
}
impl ::std::fmt::Display for Color {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::White => f.write_str("white"),
            Self::Black => f.write_str("black"),
        }
    }
}
impl ::std::str::FromStr for Color {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "white" => Ok(Self::White),
            "black" => Ok(Self::Black),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Color {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for Color {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Color {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Who may still place pieces in the draft."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Drafting {
    pub black: bool,
    pub white: bool,
}
#[doc = "An error that an engine answers with. Section 9."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EngineError {
    pub code: i64,
    #[doc = "For programs."]
    pub data: ErrorData,
    #[doc = "For people."]
    pub message: ::std::string::String,
}
#[doc = "What the engine says about itself."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EngineInfo {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub author: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "An option of the engine. Section 8."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EngineOption {
    #[doc = "The values of a `choice`."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub choices: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    pub default: OptionValue,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max: ::std::option::Option<OptionBound>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min: ::std::option::Option<OptionBound>,
    pub name: ::std::string::String,
    #[doc = "`boolean`, `integer`, `number`, `string`, `choice`, or one of a later version."]
    #[serde(rename = "type")]
    pub type_: ::std::string::String,
}
#[doc = "What an error says to programs. The kind decides which of the other fields are there."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ErrorData {
    #[doc = "The feature or the limit that the engine does not have."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub feature: ::std::option::Option<::std::string::String>,
    #[doc = "The param that is missing, unknown or malformed."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub field: ::std::option::Option<::std::string::String>,
    #[doc = "`only`, if the illegal move is in that list."]
    #[serde(
        rename = "in",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub in_: ::std::option::Option<::std::string::String>,
    #[doc = "The place of the illegal move in its list, counted from 0."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index: ::std::option::Option<u64>,
    pub kind: ErrorKind,
    #[doc = "The illegal move."]
    #[serde(
        rename = "move",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub move_: ::std::option::Option<::std::string::String>,
    #[doc = "The option that is unknown, or whose value does not fit."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub option: ::std::option::Option<::std::string::String>,
    #[doc = "The setting of a ruleset that the engine cannot play."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub setting: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<Status>,
}
#[doc = "What went wrong. Section 9."]
#[doc = r""]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[non_exhaustive]
pub enum ErrorKind {
    #[serde(rename = "parseError")]
    ParseError,
    #[serde(rename = "invalidRequest")]
    InvalidRequest,
    #[serde(rename = "unknownMethod")]
    UnknownMethod,
    #[serde(rename = "invalidParams")]
    InvalidParams,
    #[serde(rename = "engineFailure")]
    EngineFailure,
    #[serde(rename = "notInitialized")]
    NotInitialized,
    #[serde(rename = "unsupportedVersion")]
    UnsupportedVersion,
    #[serde(rename = "unsupportedRules")]
    UnsupportedRules,
    #[serde(rename = "invalidPosition")]
    InvalidPosition,
    #[serde(rename = "illegalMove")]
    IllegalMove,
    #[serde(rename = "gameOver")]
    GameOver,
    #[serde(rename = "busy")]
    Busy,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "unsupportedFeature")]
    UnsupportedFeature,
    #[serde(rename = "invalidOption")]
    InvalidOption,
}
impl ::std::fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::ParseError => f.write_str("parseError"),
            Self::InvalidRequest => f.write_str("invalidRequest"),
            Self::UnknownMethod => f.write_str("unknownMethod"),
            Self::InvalidParams => f.write_str("invalidParams"),
            Self::EngineFailure => f.write_str("engineFailure"),
            Self::NotInitialized => f.write_str("notInitialized"),
            Self::UnsupportedVersion => f.write_str("unsupportedVersion"),
            Self::UnsupportedRules => f.write_str("unsupportedRules"),
            Self::InvalidPosition => f.write_str("invalidPosition"),
            Self::IllegalMove => f.write_str("illegalMove"),
            Self::GameOver => f.write_str("gameOver"),
            Self::Busy => f.write_str("busy"),
            Self::Cancelled => f.write_str("cancelled"),
            Self::UnsupportedFeature => f.write_str("unsupportedFeature"),
            Self::InvalidOption => f.write_str("invalidOption"),
        }
    }
}
impl ::std::str::FromStr for ErrorKind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "parseError" => Ok(Self::ParseError),
            "invalidRequest" => Ok(Self::InvalidRequest),
            "unknownMethod" => Ok(Self::UnknownMethod),
            "invalidParams" => Ok(Self::InvalidParams),
            "engineFailure" => Ok(Self::EngineFailure),
            "notInitialized" => Ok(Self::NotInitialized),
            "unsupportedVersion" => Ok(Self::UnsupportedVersion),
            "unsupportedRules" => Ok(Self::UnsupportedRules),
            "invalidPosition" => Ok(Self::InvalidPosition),
            "illegalMove" => Ok(Self::IllegalMove),
            "gameOver" => Ok(Self::GameOver),
            "busy" => Ok(Self::Busy),
            "cancelled" => Ok(Self::Cancelled),
            "unsupportedFeature" => Ok(Self::UnsupportedFeature),
            "invalidOption" => Ok(Self::InvalidOption),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ErrorKind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ErrorKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ErrorKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "The start of the game and its highest tower. Section 5.1."]
#[doc = r""]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[non_exhaustive]
pub enum Format {
    #[serde(rename = "intro")]
    Intro,
    #[serde(rename = "beginner")]
    Beginner,
    #[serde(rename = "intermediate")]
    Intermediate,
    #[serde(rename = "advanced")]
    Advanced,
}
impl ::std::fmt::Display for Format {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Intro => f.write_str("intro"),
            Self::Beginner => f.write_str("beginner"),
            Self::Intermediate => f.write_str("intermediate"),
            Self::Advanced => f.write_str("advanced"),
        }
    }
}
impl ::std::str::FromStr for Format {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "intro" => Ok(Self::Intro),
            "beginner" => Ok(Self::Beginner),
            "intermediate" => Ok(Self::Intermediate),
            "advanced" => Ok(Self::Advanced),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Format {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for Format {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Format {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "The pieces in a hand: how many of each, by their letters."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(transparent)]
pub struct Hand(pub ::std::collections::HashMap<::std::string::String, ::std::num::NonZeroU64>);
impl ::std::ops::Deref for Hand {
    type Target = ::std::collections::HashMap<::std::string::String, ::std::num::NonZeroU64>;
    fn deref(&self) -> &::std::collections::HashMap<::std::string::String, ::std::num::NonZeroU64> {
        &self.0
    }
}
impl ::std::convert::From<Hand>
    for ::std::collections::HashMap<::std::string::String, ::std::num::NonZeroU64>
{
    fn from(value: Hand) -> Self {
        value.0
    }
}
impl
    ::std::convert::From<::std::collections::HashMap<::std::string::String, ::std::num::NonZeroU64>>
    for Hand
{
    fn from(
        value: ::std::collections::HashMap<::std::string::String, ::std::num::NonZeroU64>,
    ) -> Self {
        Self(value)
    }
}
#[doc = "The hands of both players."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hands {
    pub black: Hand,
    pub white: Hand,
}
#[doc = "`Id`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Id {
    Integer(i64),
    String(::std::string::String),
}
impl ::std::fmt::Display for Id {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Integer(x) => x.fmt(f),
            Self::String(x) => x.fmt(f),
        }
    }
}
impl ::std::convert::From<i64> for Id {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
#[doc = "`InitializeParams`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct InitializeParams {
    pub client: ClientInfo,
    pub versions: ::std::vec::Vec<::std::string::String>,
}
#[doc = "What an engine is, and what it can do. Section 4.1."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InitializeResult {
    #[doc = "Whether a ruleset may be given by its settings."]
    #[serde(
        rename = "customRules",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub custom_rules: ::std::option::Option<bool>,
    pub engine: EngineInfo,
    #[doc = "Some of `ponder`, `lines`, `only`, `seed`."]
    pub features: ::std::vec::Vec<::std::string::String>,
    #[doc = "The limits that it knows, besides `infinite`: `timeMs`, `nodes`, `depth`, `clock`."]
    pub limits: ::std::vec::Vec<::std::string::String>,
    pub options: ::std::vec::Vec<EngineOption>,
    #[doc = "The formats and rulesets that it plays."]
    pub rules: ::std::vec::Vec<SupportedRules>,
    #[doc = "The version of the protocol that the session uses."]
    pub version: ::std::string::String,
}
#[doc = "`LegalMovesParams`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LegalMovesParams {
    pub position: Position,
    pub rules: Rules,
}
#[doc = "The legal moves in a position. Section 4.3."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LegalMovesResult {
    #[doc = "None after the end of the game."]
    pub moves: ::std::vec::Vec<::std::string::String>,
    pub status: Status,
    #[doc = "Who is to move. Nobody after the end of the game."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub turn: ::std::option::Option<Color>,
}
#[doc = "A search ends when it reaches the first of these. There has to be one. Section 4.5."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    #[doc = "The clocks, from which the engine chooses its own time."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub clock: ::std::option::Option<Clock>,
    #[doc = "The number of moves by either side."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub depth: ::std::option::Option<::std::num::NonZeroU64>,
    #[doc = "`true`: until it is stopped. This goes with no other limit."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub infinite: ::std::option::Option<bool>,
    #[doc = "What a node is, each engine decides."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub nodes: ::std::option::Option<::std::num::NonZeroU64>,
    #[doc = "The time for this search, in milliseconds."]
    #[serde(
        rename = "timeMs",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub time_ms: ::std::option::Option<::std::num::NonZeroU64>,
}
impl ::std::default::Default for Limits {
    fn default() -> Self {
        Self {
            clock: Default::default(),
            depth: Default::default(),
            infinite: Default::default(),
            nodes: Default::default(),
            time_ms: Default::default(),
        }
    }
}
#[doc = "A line that the engine expects."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Line {
    pub moves: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub score: ::std::option::Option<Score>,
}
#[doc = "The least or the greatest value of an option."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum OptionBound {
    Integer(i64),
    Number(f64),
}
impl ::std::str::FromStr for OptionBound {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Integer(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Number(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for OptionBound {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for OptionBound {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for OptionBound {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for OptionBound {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Integer(x) => x.fmt(f),
            Self::Number(x) => x.fmt(f),
        }
    }
}
impl ::std::convert::From<i64> for OptionBound {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for OptionBound {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
#[doc = "The value of an option."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum OptionValue {
    Boolean(bool),
    Integer(i64),
    Number(f64),
    String(::std::string::String),
}
impl ::std::fmt::Display for OptionValue {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Boolean(x) => x.fmt(f),
            Self::Integer(x) => x.fmt(f),
            Self::Number(x) => x.fmt(f),
            Self::String(x) => x.fmt(f),
        }
    }
}
impl ::std::convert::From<bool> for OptionValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
impl ::std::convert::From<i64> for OptionValue {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for OptionValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
#[doc = "The clock of one player, in milliseconds."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlayerClock {
    #[doc = "The time for each move once the remaining time is used up."]
    #[serde(
        rename = "byoyomiMs",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub byoyomi_ms: ::std::option::Option<u64>,
    #[doc = "What is added after each move."]
    #[serde(
        rename = "incrementMs",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub increment_ms: ::std::option::Option<u64>,
    #[serde(rename = "remainingMs")]
    pub remaining_ms: u64,
}
#[doc = "`PonderHitParams`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PonderHitParams {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub clock: ::std::option::Option<Clock>,
    pub search: Id,
}
#[doc = "A position, as the whole game that led to it. Section 6."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Position {
    #[doc = "All moves from the start. The engine judges them."]
    pub moves: ::std::vec::Vec<::std::string::String>,
    #[doc = "Another start than that of the format."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub start: ::std::option::Option<Start>,
}
#[doc = "What a search has found so far. Section 4.6."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProgressParams {
    #[doc = "The lines that it looks at, the best first."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub lines: ::std::option::Option<::std::vec::Vec<Line>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub stats: ::std::option::Option<Stats>,
}
impl ::std::default::Default for ProgressParams {
    fn default() -> Self {
        Self {
            lines: Default::default(),
            stats: Default::default(),
        }
    }
}
#[doc = "The rules of the game. Section 5."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub format: Format,
    pub ruleset: Ruleset,
}
#[doc = "A ruleset by its name, or by its settings if the engine takes them. Section 5.2."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Ruleset {
    String(::std::string::String),
    RulesetSettings(RulesetSettings),
}
impl ::std::convert::From<RulesetSettings> for Ruleset {
    fn from(value: RulesetSettings) -> Self {
        Self::RulesetSettings(value)
    }
}
#[doc = "Section 5.2. A missing setting has its value of ligungi-0.26."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RulesetSettings {
    #[doc = "Which enemy pieces in a tower change sides when a Tactician betrays them."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub betrayal: ::std::option::Option<RulesetSettingsBetrayal>,
    #[doc = "How a player says that they have placed enough."]
    #[serde(
        rename = "draftDone",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub draft_done: ::std::option::Option<RulesetSettingsDraftDone>,
    #[doc = "When the draft ends."]
    #[serde(
        rename = "draftEnd",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub draft_end: ::std::option::Option<RulesetSettingsDraftEnd>,
    #[doc = "Whether a move may leave the own Marshal to be taken."]
    #[serde(
        rename = "exposeMarshal",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub expose_marshal: ::std::option::Option<bool>,
    #[doc = "Who moves first after the draft."]
    #[serde(
        rename = "firstMove",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub first_move: ::std::option::Option<RulesetSettingsFirstMove>,
    #[doc = "The number of moves by either side after which the game is a draw."]
    #[serde(
        rename = "plyLimit",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ply_limit: ::std::option::Option<::std::num::NonZeroU64>,
}
impl ::std::default::Default for RulesetSettings {
    fn default() -> Self {
        Self {
            betrayal: Default::default(),
            draft_done: Default::default(),
            draft_end: Default::default(),
            expose_marshal: Default::default(),
            first_move: Default::default(),
            ply_limit: Default::default(),
        }
    }
}
#[doc = "Which enemy pieces in a tower change sides when a Tactician betrays them."]
#[doc = r""]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[non_exhaustive]
pub enum RulesetSettingsBetrayal {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "any")]
    Any,
    #[serde(rename = "any-if-all")]
    AnyIfAll,
}
impl ::std::fmt::Display for RulesetSettingsBetrayal {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::All => f.write_str("all"),
            Self::Any => f.write_str("any"),
            Self::AnyIfAll => f.write_str("any-if-all"),
        }
    }
}
impl ::std::str::FromStr for RulesetSettingsBetrayal {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "all" => Ok(Self::All),
            "any" => Ok(Self::Any),
            "any-if-all" => Ok(Self::AnyIfAll),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for RulesetSettingsBetrayal {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for RulesetSettingsBetrayal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for RulesetSettingsBetrayal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "How a player says that they have placed enough."]
#[doc = r""]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[non_exhaustive]
pub enum RulesetSettingsDraftDone {
    #[serde(rename = "own-turn")]
    OwnTurn,
    #[serde(rename = "with-placement")]
    WithPlacement,
}
impl ::std::fmt::Display for RulesetSettingsDraftDone {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::OwnTurn => f.write_str("own-turn"),
            Self::WithPlacement => f.write_str("with-placement"),
        }
    }
}
impl ::std::str::FromStr for RulesetSettingsDraftDone {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "own-turn" => Ok(Self::OwnTurn),
            "with-placement" => Ok(Self::WithPlacement),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for RulesetSettingsDraftDone {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for RulesetSettingsDraftDone {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for RulesetSettingsDraftDone {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "When the draft ends."]
#[doc = r""]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[non_exhaustive]
pub enum RulesetSettingsDraftEnd {
    #[serde(rename = "second-player-done")]
    SecondPlayerDone,
    #[serde(rename = "both-done")]
    BothDone,
    #[serde(rename = "all-placed")]
    AllPlaced,
}
impl ::std::fmt::Display for RulesetSettingsDraftEnd {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::SecondPlayerDone => f.write_str("second-player-done"),
            Self::BothDone => f.write_str("both-done"),
            Self::AllPlaced => f.write_str("all-placed"),
        }
    }
}
impl ::std::str::FromStr for RulesetSettingsDraftEnd {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "second-player-done" => Ok(Self::SecondPlayerDone),
            "both-done" => Ok(Self::BothDone),
            "all-placed" => Ok(Self::AllPlaced),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for RulesetSettingsDraftEnd {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for RulesetSettingsDraftEnd {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for RulesetSettingsDraftEnd {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Who moves first after the draft."]
#[doc = r""]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[non_exhaustive]
pub enum RulesetSettingsFirstMove {
    #[serde(rename = "first-player")]
    FirstPlayer,
    #[serde(rename = "second-player")]
    SecondPlayer,
    #[serde(rename = "first-done")]
    FirstDone,
    #[serde(rename = "last-done")]
    LastDone,
}
impl ::std::fmt::Display for RulesetSettingsFirstMove {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::FirstPlayer => f.write_str("first-player"),
            Self::SecondPlayer => f.write_str("second-player"),
            Self::FirstDone => f.write_str("first-done"),
            Self::LastDone => f.write_str("last-done"),
        }
    }
}
impl ::std::str::FromStr for RulesetSettingsFirstMove {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "first-player" => Ok(Self::FirstPlayer),
            "second-player" => Ok(Self::SecondPlayer),
            "first-done" => Ok(Self::FirstDone),
            "last-done" => Ok(Self::LastDone),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for RulesetSettingsFirstMove {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for RulesetSettingsFirstMove {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for RulesetSettingsFirstMove {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "What a line is worth to the player who is to move. Section 7."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Score {
    #[doc = "100 is about one Soldier."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub cp: ::std::option::Option<i64>,
    #[doc = "3: they take the Marshal or mate within 3 moves by either side. -2: they are mated within 2."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub mate: ::std::option::Option<i64>,
    #[doc = "The chances of a win, a draw and a loss, each from 0 to 1."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub wdl: ::std::option::Option<[f64; 3usize]>,
}
impl ::std::default::Default for Score {
    fn default() -> Self {
        Self {
            cp: Default::default(),
            mate: Default::default(),
            wdl: Default::default(),
        }
    }
}
#[doc = "What to search, and for how long. Section 4.4."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SearchParams {
    #[doc = "The same text stands for the same game. Without it the search stands alone."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub game: ::std::option::Option<::std::string::String>,
    pub limits: Limits,
    #[doc = "How many different first moves to report."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub lines: ::std::option::Option<::std::num::NonZeroU64>,
    #[doc = "The first moves to choose from."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub only: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[doc = "`true`: the engine thinks in the opponent's time, and the limits do not count yet."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ponder: ::std::option::Option<bool>,
    pub position: Position,
    #[doc = "`false`: the engine sends no progress."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub progress: ::std::option::Option<bool>,
    pub rules: Rules,
    #[doc = "With one thread, a limit of `nodes` or `depth`, and a new game or none, the same seed gives the same answer."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub seed: ::std::option::Option<i64>,
}
#[doc = "What the engine would play. Section 4.4."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SearchResult {
    #[doc = "The first one begins with the move."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub lines: ::std::option::Option<::std::vec::Vec<Line>>,
    #[serde(rename = "move")]
    pub move_: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub stats: ::std::option::Option<Stats>,
}
#[doc = "`SetOptionsParams`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SetOptionsParams {
    pub options: ::std::collections::HashMap<::std::string::String, OptionValue>,
}
#[doc = "Another start of a game. Section 6.2."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Start {
    #[doc = "The ranks from 9 down to 1. [`Board`](crate::Board) reads and writes it."]
    pub board: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub drafting: ::std::option::Option<Drafting>,
    #[doc = "Who began the draft."]
    #[serde(
        rename = "firstPlayer",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub first_player: ::std::option::Option<Color>,
    pub hands: Hands,
    #[doc = "How many moves were made before."]
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ply: ::std::option::Option<u64>,
    pub turn: Color,
}
#[doc = "What a search has cost so far."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Stats {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub depth: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub nodes: ::std::option::Option<u64>,
    #[serde(
        rename = "timeMs",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub time_ms: ::std::option::Option<u64>,
}
impl ::std::default::Default for Stats {
    fn default() -> Self {
        Self {
            depth: Default::default(),
            nodes: Default::default(),
            time_ms: Default::default(),
        }
    }
}
#[doc = "Whether the game is over. If it is, there is a reason, and no winner means a draw. Section 5.4."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Status {
    pub over: bool,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<StatusReason>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub winner: ::std::option::Option<Color>,
}
#[doc = "Why the game ended. Section 5.4."]
#[doc = r""]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[non_exhaustive]
pub enum StatusReason {
    #[serde(rename = "marshal-captured")]
    MarshalCaptured,
    #[serde(rename = "ply-limit")]
    PlyLimit,
    #[serde(rename = "mate")]
    Mate,
    #[serde(rename = "stalemate")]
    Stalemate,
    #[serde(rename = "repetition")]
    Repetition,
    #[serde(rename = "insufficient-material")]
    InsufficientMaterial,
}
impl ::std::fmt::Display for StatusReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::MarshalCaptured => f.write_str("marshal-captured"),
            Self::PlyLimit => f.write_str("ply-limit"),
            Self::Mate => f.write_str("mate"),
            Self::Stalemate => f.write_str("stalemate"),
            Self::Repetition => f.write_str("repetition"),
            Self::InsufficientMaterial => f.write_str("insufficient-material"),
        }
    }
}
impl ::std::str::FromStr for StatusReason {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "marshal-captured" => Ok(Self::MarshalCaptured),
            "ply-limit" => Ok(Self::PlyLimit),
            "mate" => Ok(Self::Mate),
            "stalemate" => Ok(Self::Stalemate),
            "repetition" => Ok(Self::Repetition),
            "insufficient-material" => Ok(Self::InsufficientMaterial),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for StatusReason {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for StatusReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StatusReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`StopParams`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StopParams {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub discard: ::std::option::Option<bool>,
    pub search: Id,
}
#[doc = "The answer to a stop. Section 4.7."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct StopResult {
    #[doc = "Whether there was a search to stop."]
    pub stopped: bool,
}
#[doc = "A format and a ruleset that the engine plays."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SupportedRules {
    pub format: ::std::string::String,
    pub ruleset: ::std::string::String,
}
