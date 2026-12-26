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
#[doc = "`ClientInfo`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct ClientInfo {
    pub name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "`Clock`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    pub black: PlayerClock,
    pub white: PlayerClock,
}
#[doc = "`Color`"]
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
#[doc = "`Drafting`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Drafting {
    pub black: bool,
    pub white: bool,
}
#[doc = "Section 9."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct EngineError {
    pub code: i64,
    pub data: ErrorData,
    pub message: ::std::string::String,
}
#[doc = "`EngineInfo`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct EngineInfo {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub author: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "Section 8."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct EngineOption {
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
    #[doc = "boolean, integer, number, string, choice"]
    #[serde(rename = "type")]
    pub type_: ::std::string::String,
}
#[doc = "`ErrorData`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct ErrorData {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub feature: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub field: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "in",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub in_: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index: ::std::option::Option<u64>,
    pub kind: ErrorKind,
    #[serde(
        rename = "move",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub move_: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub option: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub setting: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<Status>,
}
#[doc = "`ErrorKind`"]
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
#[doc = "`Format`"]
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
#[doc = "`Hand`"]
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
#[doc = "`Hands`"]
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
#[doc = "`InitializeResult`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct InitializeResult {
    #[serde(
        rename = "customRules",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub custom_rules: ::std::option::Option<bool>,
    pub engine: EngineInfo,
    #[doc = "ponder, lines, only, seed"]
    pub features: ::std::vec::Vec<::std::string::String>,
    #[doc = "timeMs, nodes, depth, clock"]
    pub limits: ::std::vec::Vec<::std::string::String>,
    pub options: ::std::vec::Vec<EngineOption>,
    pub rules: ::std::vec::Vec<SupportedRules>,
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
#[doc = "`LegalMovesResult`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct LegalMovesResult {
    pub moves: ::std::vec::Vec<::std::string::String>,
    pub status: Status,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub turn: ::std::option::Option<Color>,
}
#[doc = "Section 4.5."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub clock: ::std::option::Option<Clock>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub depth: ::std::option::Option<::std::num::NonZeroU64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub infinite: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub nodes: ::std::option::Option<::std::num::NonZeroU64>,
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
#[doc = "`Line`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct Line {
    pub moves: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub score: ::std::option::Option<Score>,
}
#[doc = "`OptionBound`"]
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
#[doc = "`OptionValue`"]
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
#[doc = "`PingParams`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PingParams {}
impl ::std::default::Default for PingParams {
    fn default() -> Self {
        Self {}
    }
}
#[doc = "`PingResult`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(transparent)]
pub struct PingResult(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for PingResult {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<PingResult>
    for ::serde_json::Map<::std::string::String, ::serde_json::Value>
{
    fn from(value: PingResult) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    for PingResult
{
    fn from(value: ::serde_json::Map<::std::string::String, ::serde_json::Value>) -> Self {
        Self(value)
    }
}
#[doc = "`PlayerClock`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlayerClock {
    #[serde(
        rename = "byoyomiMs",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub byoyomi_ms: ::std::option::Option<u64>,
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
#[doc = "`PonderHitResult`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(transparent)]
pub struct PonderHitResult(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for PonderHitResult {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<PonderHitResult>
    for ::serde_json::Map<::std::string::String, ::serde_json::Value>
{
    fn from(value: PonderHitResult) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    for PonderHitResult
{
    fn from(value: ::serde_json::Map<::std::string::String, ::serde_json::Value>) -> Self {
        Self(value)
    }
}
#[doc = "Section 6."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Position {
    #[doc = "Moves of section 6.4. Text that is none is no error of the message: the engine answers illegalMove."]
    pub moves: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub start: ::std::option::Option<Start>,
}
#[doc = "`ProgressParams`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct ProgressParams {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub lines: ::std::option::Option<::std::vec::Vec<Line>>,
    pub search: Id,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub stats: ::std::option::Option<Stats>,
}
#[doc = "Section 5."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub format: Format,
    pub ruleset: Ruleset,
}
#[doc = "`Ruleset`"]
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
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub betrayal: ::std::option::Option<RulesetSettingsBetrayal>,
    #[serde(
        rename = "draftDone",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub draft_done: ::std::option::Option<RulesetSettingsDraftDone>,
    #[serde(
        rename = "draftEnd",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub draft_end: ::std::option::Option<RulesetSettingsDraftEnd>,
    #[serde(
        rename = "exposeMarshal",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub expose_marshal: ::std::option::Option<bool>,
    #[serde(
        rename = "firstMove",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub first_move: ::std::option::Option<RulesetSettingsFirstMove>,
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
#[doc = "`RulesetSettingsBetrayal`"]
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
#[doc = "`RulesetSettingsDraftDone`"]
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
#[doc = "`RulesetSettingsDraftEnd`"]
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
#[doc = "`RulesetSettingsFirstMove`"]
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
#[doc = "Section 7."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct Score {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub cp: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub mate: ::std::option::Option<i64>,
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
#[doc = "`SearchParams`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SearchParams {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub game: ::std::option::Option<::std::string::String>,
    pub limits: Limits,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub lines: ::std::option::Option<::std::num::NonZeroU64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub only: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ponder: ::std::option::Option<bool>,
    pub position: Position,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub progress: ::std::option::Option<bool>,
    pub rules: Rules,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub seed: ::std::option::Option<i64>,
}
#[doc = "`SearchResult`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct SearchResult {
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
#[doc = "`SetOptionsResult`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(transparent)]
pub struct SetOptionsResult(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for SetOptionsResult {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<SetOptionsResult>
    for ::serde_json::Map<::std::string::String, ::serde_json::Value>
{
    fn from(value: SetOptionsResult) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    for SetOptionsResult
{
    fn from(value: ::serde_json::Map<::std::string::String, ::serde_json::Value>) -> Self {
        Self(value)
    }
}
#[doc = "Section 6.2."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Start {
    pub board: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub drafting: ::std::option::Option<Drafting>,
    #[serde(
        rename = "firstPlayer",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub first_player: ::std::option::Option<Color>,
    pub hands: Hands,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ply: ::std::option::Option<u64>,
    pub turn: Color,
}
#[doc = "`Stats`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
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
#[doc = "Section 5.4. `winner` and `reason` are there if `over` is true; `winner` is null for a draw."]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct Status {
    pub over: bool,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<StatusReason>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub winner: ::std::option::Option<Color>,
}
#[doc = "`StatusReason`"]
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
#[doc = "`StopResult`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct StopResult {
    pub stopped: bool,
}
#[doc = "`SupportedRules`"]
#[doc = r""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, PartialEq)]
pub struct SupportedRules {
    pub format: ::std::string::String,
    pub ruleset: ::std::string::String,
}
