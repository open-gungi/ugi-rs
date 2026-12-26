//! What an engine sends, against `spec/ugi.schema.json`.
//!
//! `serde` alone lets too much pass: an array for an object, `null` for a field that is absent,
//! any number, any text for a move, a field that is missing beside another. So a value is held
//! against its shape before `serde` makes a type of it.

use std::collections::HashSet;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::notation::Move;
use crate::session::VERSIONS;
use crate::types::{
    EngineError, InitializeResult, LegalMovesResult, ProgressParams, SearchResult, StopResult,
};

/// What does not fit, to be read behind the name of the value: `.stats.nodes is not ...`.
pub(crate) type Misfit = String;

type Object = Map<String, Value>;

/// The greatest whole number of the protocol, 2^53 - 1.
const GREATEST: i64 = 9_007_199_254_740_991;

enum Shape {
    Bool,
    Text,
    /// Text that is not empty.
    Name,
    Move,
    /// One of these words.
    Word(&'static [&'static str]),
    /// White, black or `null`.
    Winner,
    /// A whole number, at least this.
    Integer(i64),
    Number,
    /// A number from 0 to 1.
    Chance,
    /// A boolean, a number or text.
    Scalar,
    /// A list of at least so many.
    List(&'static Shape, usize),
    /// A list in which nothing is twice.
    Set(&'static Shape),
    /// An object with these fields, and what they ask of each other.
    Object(&'static [Field], fn(&Object) -> Result<(), Misfit>),
}

struct Field {
    name: &'static str,
    required: bool,
    shape: Shape,
}

const fn must(name: &'static str, shape: Shape) -> Field {
    Field {
        name,
        required: true,
        shape,
    }
}

const fn may(name: &'static str, shape: Shape) -> Field {
    Field {
        name,
        required: false,
        shape,
    }
}

const fn object(fields: &'static [Field]) -> Shape {
    Shape::Object(fields, |_| Ok(()))
}

const ANY_INTEGER: Shape = Shape::Integer(-GREATEST);
const COLOR: Shape = Shape::Word(&["white", "black"]);

const STATUS: Shape = Shape::Object(&[must("over", Shape::Bool)], |status| {
    if is_over(status) {
        check_fields(OVER, status)
    } else {
        Ok(())
    }
});

const OVER: &[Field] = &[
    must("winner", Shape::Winner),
    must(
        "reason",
        Shape::Word(&[
            "marshal-captured",
            "ply-limit",
            "mate",
            "stalemate",
            "repetition",
            "insufficient-material",
        ]),
    ),
];

fn is_over(status: &Object) -> bool {
    status.get("over") == Some(&Value::Bool(true))
}

const SCORE: Shape = Shape::Object(
    &[
        may("wdl", Shape::List(&Shape::Chance, 3)),
        may("cp", ANY_INTEGER),
        may("mate", ANY_INTEGER),
    ],
    |score| match (score.get("wdl"), score.get("cp"), score.get("mate")) {
        (None, None, None) => misfit(" has none of wdl, cp and mate"),
        (Some(Value::Array(wdl)), ..) if wdl.len() != 3 => misfit(".wdl has more than 3 numbers"),
        (.., Some(mate)) if mate.as_i64() == Some(0) => misfit(".mate is 0"),
        _ => Ok(()),
    },
);

const LINE: Shape = object(&[
    must("moves", Shape::List(&Shape::Move, 1)),
    may("score", SCORE),
]);
const LINES: Shape = Shape::List(&LINE, 0);

const STATS: Shape = object(&[
    may("nodes", Shape::Integer(0)),
    may("depth", Shape::Integer(0)),
    may("timeMs", Shape::Integer(0)),
]);

const SEARCH: Shape = object(&[
    must("move", Shape::Move),
    may("lines", LINES),
    may("stats", STATS),
]);

/// `search` is looked at where it is looked up.
const PROGRESS: Shape = object(&[may("lines", LINES), may("stats", STATS)]);

const STOP: Shape = object(&[must("stopped", Shape::Bool)]);

const LEGAL_MOVES: Shape = Shape::Object(
    &[
        must("moves", Shape::Set(&Shape::Move)),
        may("turn", COLOR),
        must("status", STATUS),
    ],
    |result| {
        let over = result["status"].as_object().is_some_and(is_over);
        let no_moves = result["moves"].as_array().is_some_and(Vec::is_empty);
        match (over, result.contains_key("turn")) {
            (true, true) => misfit(".turn is there after the end of the game"),
            (true, false) if !no_moves => misfit(".moves has moves after the end of the game"),
            (false, false) => misfit(".turn is missing"),
            _ => Ok(()),
        }
    },
);

const CHOICES: Shape = Shape::List(&Shape::Text, 1);

const OPTION: Shape = Shape::Object(
    &[
        must("name", Shape::Name),
        may("description", Shape::Text),
        must("type", Shape::Text),
        must("default", Shape::Scalar),
        may("min", Shape::Number),
        may("max", Shape::Number),
        may("choices", CHOICES),
    ],
    |option| match TYPES.iter().find(|(name, _)| option["type"] == *name) {
        Some((_, fields)) => check_fields(fields, option),
        None => Ok(()),
    },
);

/// Section 8 of the protocol: what each type asks of an option.
const TYPES: &[(&str, &[Field])] = &[
    ("boolean", &[must("default", Shape::Bool)]),
    ("integer", &[must("default", ANY_INTEGER)]),
    ("number", &[must("default", Shape::Number)]),
    ("string", &[must("default", Shape::Text)]),
    (
        "choice",
        &[must("default", Shape::Text), must("choices", CHOICES)],
    ),
];

const ENGINE: Shape = object(&[
    must("name", Shape::Text),
    may("version", Shape::Text),
    may("author", Shape::Text),
    may("url", Shape::Text),
]);

const RULES: Shape = object(&[must("format", Shape::Text), must("ruleset", Shape::Text)]);

const INITIALIZE: Shape = Shape::Object(
    &[
        must("version", Shape::Word(VERSIONS)),
        must("engine", ENGINE),
        must("rules", Shape::List(&RULES, 1)),
        may("customRules", Shape::Bool),
        must("limits", Shape::Set(&Shape::Text)),
        must("features", Shape::Set(&Shape::Text)),
        must("options", Shape::List(&OPTION, 0)),
    ],
    |result| {
        let limits = result["limits"].as_array();
        if limits.is_some_and(|limits| limits.contains(&"timeMs".into())) {
            Ok(())
        } else {
            misfit(".limits is without timeMs")
        }
    },
);

const ERROR: Shape = Shape::Object(
    &[
        must("code", ANY_INTEGER),
        must("message", Shape::Text),
        must("data", object(&[must("kind", Shape::Text)])),
    ],
    |error| {
        let data = &error["data"];
        let known = ERRORS.iter().find(|(kind, ..)| data["kind"] == *kind);
        let Some((_, code, fields)) = known else {
            return misfit(".data.kind is not known");
        };
        if error["code"] != *code {
            return misfit(".code is that of another kind");
        }
        let data = data.as_object().ok_or(" is not an object")?;
        check_fields(fields, data).map_err(|misfit| format!(".data{misfit}"))
    },
);

/// Section 9 of the protocol: kind, code, and what else is in `data`.
const ERRORS: &[(&str, i64, &[Field])] = &[
    ("parseError", -32700, &[]),
    ("invalidRequest", -32600, &[]),
    ("unknownMethod", -32601, &[]),
    ("invalidParams", -32602, &[must("field", Shape::Text)]),
    ("engineFailure", -32603, &[]),
    ("notInitialized", 1, &[]),
    ("unsupportedVersion", 2, &[]),
    ("unsupportedRules", 3, &[may("setting", Shape::Text)]),
    ("invalidPosition", 4, &[]),
    (
        "illegalMove",
        5,
        &[
            must("index", Shape::Integer(0)),
            must("move", Shape::Text),
            may("in", Shape::Word(&["only"])),
        ],
    ),
    ("gameOver", 6, &[must("status", STATUS)]),
    ("busy", 7, &[]),
    ("cancelled", 8, &[]),
    ("unsupportedFeature", 9, &[must("feature", Shape::Text)]),
    ("invalidOption", 10, &[must("option", Shape::Text)]),
];

fn misfit(what: &str) -> Result<(), Misfit> {
    Err(what.to_owned())
}

fn check(shape: &Shape, value: &Value) -> Result<(), Misfit> {
    let (fits, expected) = match shape {
        Shape::Bool => (value.is_boolean(), "a boolean"),
        Shape::Text => (value.is_string(), "text"),
        Shape::Name => (
            value.as_str().is_some_and(|text| !text.is_empty()),
            "a name",
        ),
        Shape::Move => (
            value
                .as_str()
                .is_some_and(|text| text.parse::<Move>().is_ok()),
            "a move",
        ),
        Shape::Word(words) => (
            value.as_str().is_some_and(|text| words.contains(&text)),
            "a word that belongs here",
        ),
        Shape::Winner => {
            return if value.is_null() {
                Ok(())
            } else {
                check(&COLOR, value)
            };
        }
        Shape::Integer(least) => (
            value
                .as_i64()
                .is_some_and(|number| (*least..=GREATEST).contains(&number)),
            "a whole number that belongs here",
        ),
        Shape::Number => (value.is_number(), "a number"),
        Shape::Chance => (
            value
                .as_f64()
                .is_some_and(|number| (0.0..=1.0).contains(&number)),
            "a number from 0 to 1",
        ),
        Shape::Scalar => (
            value.is_boolean() || value.is_number() || value.is_string(),
            "a boolean, a number or text",
        ),
        Shape::List(shape, least) => return check_list(shape, *least, value),
        Shape::Set(shape) => {
            check_list(shape, 0, value)?;
            let items = value.as_array().map_or(&[][..], Vec::as_slice);
            let different: HashSet<_> = items.iter().map(Value::as_str).collect();
            (different.len() == items.len(), "a list without repetitions")
        }
        Shape::Object(fields, rule) => {
            let object = value.as_object().ok_or(" is not an object")?;
            check_fields(fields, object)?;
            return rule(object);
        }
    };
    if fits {
        Ok(())
    } else {
        Err(format!(" is not {expected}"))
    }
}

fn check_list(shape: &Shape, least: usize, value: &Value) -> Result<(), Misfit> {
    let items = value.as_array().ok_or(" is not a list")?;
    if items.len() < least {
        return misfit(" is too short");
    }
    for (index, item) in items.iter().enumerate() {
        check(shape, item).map_err(|misfit| format!("[{index}]{misfit}"))?;
    }
    Ok(())
}

fn check_fields(fields: &[Field], object: &Object) -> Result<(), Misfit> {
    for Field {
        name,
        required,
        shape,
    } in fields
    {
        match object.get(*name) {
            Some(value) => check(shape, value).map_err(|misfit| format!(".{name}{misfit}"))?,
            None if *required => return Err(format!(".{name} is missing")),
            None => {}
        }
    }
    Ok(())
}

/// What an engine sends in answer to a request, or as progress.
pub(crate) trait FromEngine: Sized {
    /// Takes the value if it fits the schema.
    fn read(value: Value) -> Result<Self, Misfit>;
}

/// `ping` and others are answered by an object that says nothing.
impl FromEngine for () {
    fn read(value: Value) -> Result<Self, Misfit> {
        check(&object(&[]), &value)
    }
}

fn read<T: DeserializeOwned>(shape: &Shape, value: Value) -> Result<T, Misfit> {
    check(shape, &value)?;
    serde_json::from_value(value).map_err(|error| format!(" does not fit: {error}"))
}

macro_rules! from_engine {
    ($($type:ty: $shape:expr;)*) => {$(
        impl FromEngine for $type {
            fn read(value: Value) -> Result<Self, Misfit> {
                read(&$shape, value)
            }
        }
    )*};
}

from_engine! {
    InitializeResult: INITIALIZE;
    LegalMovesResult: LEGAL_MOVES;
    SearchResult: SEARCH;
    StopResult: STOP;
    ProgressParams: PROGRESS;
    EngineError: ERROR;
}
