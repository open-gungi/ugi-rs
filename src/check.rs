//! What an engine and what the program sends, against `spec/ugi.schema.json`.
//!
//! What an engine sends: `serde` alone lets too much pass, such as an array for an object, `null`
//! for a field that is absent, any number, any text for a move, a field that is missing beside
//! another. So a value is held against its shape before `serde` makes a type of it.
//!
//! What the program sends: only what its types do not see to.

use std::collections::HashSet;
use std::fmt::Display;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::notation::{Move, PieceKind, split_board};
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
    Board,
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
    (
        "integer",
        &[
            must("default", ANY_INTEGER),
            may("min", ANY_INTEGER),
            may("max", ANY_INTEGER),
        ],
    ),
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

/// The params of each method, as far as their types leave something open.
const PARAMS: &[(&str, Shape)] = &[
    (
        "setOptions",
        object(&[must(
            "options",
            Shape::Object(&[], |options| {
                options.iter().try_for_each(|(name, value)| {
                    let whole = value.is_i64() || value.is_u64();
                    let shape = if whole { ANY_INTEGER } else { Shape::Scalar };
                    check(&shape, value).map_err(|misfit| format!(".{name}{misfit}"))
                })
            }),
        )]),
    ),
    (
        "legalMoves",
        object(&[must("rules", RULES_TO_USE), must("position", POSITION)]),
    ),
    (
        "search",
        object(&[
            must("rules", RULES_TO_USE),
            must("position", POSITION),
            must("limits", LIMITS),
            may("lines", Shape::Integer(1)),
            may("only", Shape::List(&Shape::Text, 1)),
            may("seed", ANY_INTEGER),
        ]),
    ),
    ("ponderHit", object(&[may("clock", CLOCK)])),
];

const RULES_TO_USE: Shape = Shape::Object(&[], |rules| {
    let ruleset = &rules["ruleset"];
    let shape = if ruleset.is_string() {
        Shape::Name
    } else {
        RULESET
    };
    check(&shape, ruleset).map_err(|misfit| format!(".ruleset{misfit}"))
});

const RULESET: Shape = object(&[may("plyLimit", Shape::Integer(1))]);

const POSITION: Shape = object(&[may(
    "start",
    object(&[
        must("board", Shape::Board),
        must("hands", object(&[must("white", HAND), must("black", HAND)])),
        may("ply", Shape::Integer(0)),
    ]),
)]);

const HAND: Shape = Shape::Object(&[], |hand| {
    hand.iter().try_for_each(|(piece, count)| {
        let known = PieceKind::ALL
            .iter()
            .any(|kind| *piece == kind.letter().to_string());
        if !known {
            return Err(format!(" has {piece:?}, which is no piece"));
        }
        check(&Shape::Integer(1), count).map_err(|misfit| format!(".{piece}{misfit}"))
    })
});

const LIMITS: Shape = Shape::Object(
    &[
        may("timeMs", Shape::Integer(1)),
        may("nodes", Shape::Integer(1)),
        may("depth", Shape::Integer(1)),
        may("clock", CLOCK),
    ],
    |limits| match limits.get("infinite") {
        None if limits.is_empty() => misfit(" has no limit"),
        None => Ok(()),
        Some(Value::Bool(true)) if limits.len() == 1 => Ok(()),
        Some(Value::Bool(true)) => misfit(".infinite is not the only limit"),
        Some(_) => misfit(".infinite is not true"),
    },
);

const CLOCK: Shape = object(&[must("white", PLAYER_CLOCK), must("black", PLAYER_CLOCK)]);

const PLAYER_CLOCK: Shape = object(&[
    must("remainingMs", Shape::Integer(0)),
    may("incrementMs", Shape::Integer(0)),
    may("byoyomiMs", Shape::Integer(0)),
]);

/// Whether the program may send these params.
pub(crate) fn check_params(method: &str, params: &Value) -> Result<(), Misfit> {
    match PARAMS.iter().find(|(name, _)| *name == method) {
        Some((_, shape)) => check(shape, params).map_err(|misfit| format!("params{misfit}")),
        None => Ok(()),
    }
}

fn misfit(what: &str) -> Result<(), Misfit> {
    Err(what.to_owned())
}

fn check(shape: &Shape, value: &Value) -> Result<(), Misfit> {
    let text = value.as_str();
    match shape {
        Shape::Bool => expect(value.is_boolean(), "a boolean"),
        Shape::Text => expect(value.is_string(), "text"),
        Shape::Name => expect(text.is_some_and(|text| !text.is_empty()), "a name"),
        Shape::Move => expect(
            text.is_some_and(|text| text.parse::<Move>().is_ok()),
            "a move",
        ),
        Shape::Board => expect(
            text.is_some_and(|text| split_board(text).is_some()),
            "a board",
        ),
        Shape::Word(words) => expect(
            text.is_some_and(|text| words.contains(&text)),
            format_args!("one of {}", words.join(", ")),
        ),
        Shape::Winner if value.is_null() => Ok(()),
        Shape::Winner => check(&COLOR, value),
        Shape::Integer(least) => expect(
            value
                .as_i64()
                .is_some_and(|number| (*least..=GREATEST).contains(&number)),
            format_args!("a whole number from {least} to {GREATEST}"),
        ),
        Shape::Number => expect(value.is_number(), "a number"),
        Shape::Chance => expect(
            value
                .as_f64()
                .is_some_and(|number| (0.0..=1.0).contains(&number)),
            "a number from 0 to 1",
        ),
        Shape::Scalar => expect(
            value.is_boolean() || value.is_number() || value.is_string(),
            "a boolean, a number or text",
        ),
        Shape::List(of, least) => {
            let items = value.as_array().ok_or(" is not a list")?;
            for (index, item) in items.iter().enumerate() {
                check(of, item).map_err(|misfit| format!("[{index}]{misfit}"))?;
            }
            expect(items.len() >= *least, "long enough")
        }
        Shape::Set(of) => {
            check(&Shape::List(of, 0), value)?;
            let items = value.as_array().map_or(&[][..], Vec::as_slice);
            let different: HashSet<_> = items.iter().map(Value::as_str).collect();
            expect(different.len() == items.len(), "without repetitions")
        }
        Shape::Object(fields, rule) => {
            let object = value.as_object().ok_or(" is not an object")?;
            check_fields(fields, object)?;
            rule(object)
        }
    }
}

fn expect(fits: bool, expected: impl Display) -> Result<(), Misfit> {
    if fits {
        Ok(())
    } else {
        Err(format!(" is not {expected}"))
    }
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
    make(value)
}

fn make<T: DeserializeOwned>(value: Value) -> Result<T, Misfit> {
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
    SearchResult: SEARCH;
    StopResult: STOP;
    ProgressParams: PROGRESS;
}

impl FromEngine for LegalMovesResult {
    fn read(mut value: Value) -> Result<Self, Misfit> {
        check(&LEGAL_MOVES, &value)?;
        tidy_status(&mut value);
        make(value)
    }
}

impl FromEngine for EngineError {
    fn read(mut value: Value) -> Result<Self, Misfit> {
        check(&ERROR, &value)?;
        if let Some(Value::Object(data)) = value.get_mut("data") {
            let fields = ERRORS.iter().find(|(kind, ..)| data["kind"] == *kind);
            let fields = fields.map_or(&[][..], |(.., fields)| fields);
            data.retain(|name, _| name == "kind" || fields.iter().any(|field| field.name == name));
        }
        if let Some(data) = value.get_mut("data") {
            tidy_status(data);
        }
        make(value)
    }
}

/// The types have a field for each that a value can have, and look at what is in it also where it
/// means nothing. There the schema lets everything pass, so it is taken out: here the winner and
/// the reason in a `status` that is not the end.
fn tidy_status(value: &mut Value) {
    if let Some(Value::Object(status)) = value.get_mut("status") {
        if !is_over(status) {
            status.retain(|name, _| name == "over");
        }
    }
}
