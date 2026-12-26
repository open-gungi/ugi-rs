//! Section 6 of the protocol: squares, moves and boards as text.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::str::FromStr;

use crate::types::Color;

/// Text that is no square, move or board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotationError {
    what: &'static str,
    text: String,
}

impl NotationError {
    fn new(what: &'static str, text: &str) -> Self {
        Self {
            what,
            text: text.to_owned(),
        }
    }
}

impl fmt::Display for NotationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is no {}", self.text, self.what)
    }
}

impl std::error::Error for NotationError {}

/// One of the 14 kinds of pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum PieceKind {
    Marshal,
    General,
    LieutenantGeneral,
    MajorGeneral,
    Samurai,
    Lancer,
    Rider,
    Spy,
    Fortress,
    Soldier,
    Cannon,
    Archer,
    Musketeer,
    Tactician,
}

impl PieceKind {
    /// All of them.
    pub const ALL: [Self; 14] = [
        Self::Marshal,
        Self::General,
        Self::LieutenantGeneral,
        Self::MajorGeneral,
        Self::Samurai,
        Self::Lancer,
        Self::Rider,
        Self::Spy,
        Self::Fortress,
        Self::Soldier,
        Self::Cannon,
        Self::Archer,
        Self::Musketeer,
        Self::Tactician,
    ];

    /// Its letter, upper case.
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Self::Marshal => 'M',
            Self::General => 'G',
            Self::LieutenantGeneral => 'L',
            Self::MajorGeneral => 'J',
            Self::Samurai => 'S',
            Self::Lancer => 'N',
            Self::Rider => 'R',
            Self::Spy => 'Y',
            Self::Fortress => 'F',
            Self::Soldier => 'P',
            Self::Cannon => 'C',
            Self::Archer => 'A',
            Self::Musketeer => 'K',
            Self::Tactician => 'T',
        }
    }

    /// The kind with this upper case letter.
    #[must_use]
    pub fn from_letter(letter: char) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.letter() == letter)
    }
}

/// A piece on the board. Its letter is upper case for White and lower case for Black.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub struct Piece {
    pub color: Color,
    pub kind: PieceKind,
}

impl Piece {
    fn from_letter(letter: char) -> Option<Self> {
        let color = if letter.is_ascii_uppercase() {
            Color::White
        } else {
            Color::Black
        };
        let kind = PieceKind::from_letter(letter.to_ascii_uppercase())?;
        Some(Self { color, kind })
    }
}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char(match self.color {
            Color::White => self.kind.letter(),
            Color::Black => self.kind.letter().to_ascii_lowercase(),
        })
    }
}

/// A square, from `a1` in White's left corner to `i9`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Square {
    file: char,
    rank: u8,
}

impl Square {
    /// The square on a file from `a` to `i` and a rank from 1 to 9.
    #[must_use]
    pub fn new(file: char, rank: u8) -> Option<Self> {
        (matches!(file, 'a'..='i') && matches!(rank, 1..=9)).then_some(Self { file, rank })
    }

    /// `a` to `i`.
    #[must_use]
    pub const fn file(self) -> char {
        self.file
    }

    /// 1 to 9.
    #[must_use]
    pub const fn rank(self) -> u8 {
        self.rank
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.file, self.rank)
    }
}

impl FromStr for Square {
    type Err = NotationError;

    fn from_str(text: &str) -> Result<Self, NotationError> {
        match split_square(text) {
            Some((square, "")) => Ok(square),
            _ => Err(NotationError::new("square", text)),
        }
    }
}

/// The square that the text begins with, and what comes behind it.
fn split_square(text: &str) -> Option<(Square, &str)> {
    let mut letters = text.chars();
    let file = letters.next()?;
    let rank = letters.next()?.to_digit(10)?;
    let square = Square::new(file, u8::try_from(rank).ok()?)?;
    Some((square, letters.as_str()))
}

/// Which pieces of the tower change sides when a Tactician lands on it. By default none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Betray {
    /// The one at the bottom, tier 1.
    pub first: bool,
    /// The one above it, tier 2.
    pub second: bool,
}

impl fmt::Display for Betray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match (self.first, self.second) {
            (false, false) => "",
            (true, false) => "^1",
            (false, true) => "^2",
            (true, true) => "^12",
        })
    }
}

/// The betrayal that the text begins with, and what comes behind it.
fn split_betray(text: &str) -> (Betray, &str) {
    // The longest first: `^1` is also the start of `^12`.
    for (first, second) in [(true, true), (true, false), (false, true)] {
        let betray = Betray { first, second };
        if let Some(rest) = text.strip_prefix(&betray.to_string()) {
            return (betray, rest);
        }
    }
    (Betray::default(), text)
}

/// What a piece on the board does on the square it goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// The square is empty.
    Move,
    /// It goes onto the tower, without capturing.
    Stack(Betray),
    /// It captures the tower.
    Capture,
}

/// A move. [`FromStr`] and [`Display`](fmt::Display) read and write it.
///
/// ```
/// use ugi_client::{Action, Move};
///
/// let text = "e3e4x";
/// let mv: Move = text.parse()?;
/// assert!(matches!(mv, Move::Board { action: Action::Capture, .. }));
/// assert_eq!(mv.to_string(), text);
/// # Ok::<(), ugi_client::NotationError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Move {
    /// The player ends their draft, where that takes a turn of its own.
    Done,
    /// A piece from the hand, also in the draft.
    Drop {
        /// The piece.
        piece: PieceKind,
        /// Where it goes.
        to: Square,
        /// Who changes sides, if it is a Tactician.
        betray: Betray,
        /// The player ends their draft with it, where that goes together with a placement.
        done: bool,
    },
    /// A piece on the board.
    Board {
        /// Where it comes from.
        from: Square,
        /// Where it goes.
        to: Square,
        /// What it does there.
        action: Action,
    },
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Done => write!(f, "done"),
            Self::Drop {
                piece,
                to,
                betray,
                done,
            } => {
                let done = if *done { "!" } else { "" };
                write!(f, "{}*{to}{betray}{done}", piece.letter())
            }
            Self::Board { from, to, action } => match action {
                Action::Move => write!(f, "{from}{to}"),
                Action::Stack(betray) => write!(f, "{from}{to}={betray}"),
                Action::Capture => write!(f, "{from}{to}x"),
            },
        }
    }
}

impl FromStr for Move {
    type Err = NotationError;

    fn from_str(text: &str) -> Result<Self, NotationError> {
        parse_move(text).ok_or_else(|| NotationError::new("move", text))
    }
}

fn parse_move(text: &str) -> Option<Move> {
    if text == "done" {
        return Some(Move::Done);
    }
    if let Some((letter, rest)) = text.split_once('*') {
        let mut letters = letter.chars();
        let piece = PieceKind::from_letter(letters.next()?)?;
        let (to, rest) = split_square(rest)?;
        let (betray, rest) = split_betray(rest);
        let done = match (letters.next(), rest) {
            (None, "") => false,
            (None, "!") => true,
            _ => return None,
        };
        return Some(Move::Drop {
            piece,
            to,
            betray,
            done,
        });
    }
    let (from, rest) = split_square(text)?;
    let (to, rest) = split_square(rest)?;
    let action = match rest {
        "" => Action::Move,
        "x" => Action::Capture,
        _ => match split_betray(rest.strip_prefix('=')?) {
            (betray, "") => Action::Stack(betray),
            _ => return None,
        },
    };
    Some(Move::Board { from, to, action })
}

/// The towers on a board. [`FromStr`] and [`Display`](fmt::Display) read and write it as in
/// [`Start::board`](crate::types::Start::board).
///
/// ```
/// use ugi_client::{Board, Square};
///
/// let board: Board = "4m4/9/9/9/3(pN)5/9/9/9/4M4".parse()?;
/// let tower: String = board.tower("d5".parse()?).iter().map(ToString::to_string).collect();
/// assert_eq!(tower, "pN");
/// # Ok::<(), ugi_client::NotationError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Board {
    /// None of them is empty.
    towers: BTreeMap<Square, Vec<Piece>>,
}

impl Board {
    /// The pieces on a square from bottom to top; none if it is empty.
    #[must_use]
    pub fn tower(&self, square: Square) -> &[Piece] {
        self.towers.get(&square).map_or(&[], Vec::as_slice)
    }

    /// Puts these pieces on a square, from bottom to top, in place of what is there.
    ///
    /// # Errors
    ///
    /// If they are more than three, which no text can say.
    pub fn set_tower(&mut self, square: Square, pieces: &[Piece]) -> Result<(), NotationError> {
        match pieces {
            [] => drop(self.towers.remove(&square)),
            [_] | [_, _] | [_, _, _] => drop(self.towers.insert(square, pieces.to_vec())),
            _ => {
                let letters: String = pieces.iter().map(ToString::to_string).collect();
                return Err(NotationError::new("tower", &letters));
            }
        }
        Ok(())
    }

    /// The squares that are not empty, each with its tower from bottom to top.
    pub fn towers(&self) -> impl Iterator<Item = (Square, &[Piece])> {
        self.towers
            .iter()
            .map(|(square, tower)| (*square, tower.as_slice()))
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for rank in (1..=9).rev() {
            let mut empty = 0;
            for file in 'a'..='i' {
                let tower = self.tower(Square { file, rank });
                if tower.is_empty() {
                    empty += 1;
                    continue;
                }
                if empty > 0 {
                    write!(f, "{empty}")?;
                    empty = 0;
                }
                let (before, after) = if tower.len() > 1 {
                    ("(", ")")
                } else {
                    ("", "")
                };
                f.write_str(before)?;
                tower.iter().try_for_each(|piece| write!(f, "{piece}"))?;
                f.write_str(after)?;
            }
            if empty > 0 {
                write!(f, "{empty}")?;
            }
            if rank > 1 {
                f.write_char('/')?;
            }
        }
        Ok(())
    }
}

impl FromStr for Board {
    type Err = NotationError;

    fn from_str(text: &str) -> Result<Self, NotationError> {
        parse_board(text).ok_or_else(|| NotationError::new("board", text))
    }
}

fn parse_board(text: &str) -> Option<Board> {
    let mut board = Board::default();
    for (rank, towers) in (1..=9).rev().zip(split_board(text)?) {
        if towers.len() != 9 {
            return None;
        }
        for (file, tower) in ('a'..='i').zip(towers) {
            board.set_tower(Square { file, rank }, &tower).ok()?;
        }
    }
    Some(board)
}

/// The nine ranks of a board with their towers, empty squares too. The schema asks for this much;
/// how many squares a rank has is not counted yet.
pub(crate) fn split_board(text: &str) -> Option<Vec<Vec<Vec<Piece>>>> {
    let ranks: Option<Vec<_>> = text.split('/').map(split_rank).collect();
    ranks.filter(|ranks| ranks.len() == 9)
}

fn split_rank(text: &str) -> Option<Vec<Vec<Piece>>> {
    let mut towers = Vec::new();
    let mut letters = text.chars();
    let mut after_number = false;
    while let Some(letter) = letters.next() {
        if let '1'..='9' = letter {
            if after_number {
                return None;
            }
            after_number = true;
            towers.resize(towers.len() + letter.to_digit(10)? as usize, Vec::new());
            continue;
        }
        after_number = false;
        let tower: Option<Vec<Piece>> = if letter == '(' {
            let (tower, rest) = letters.as_str().split_once(')')?;
            letters = rest.chars();
            let tower: Option<Vec<Piece>> = tower.chars().map(Piece::from_letter).collect();
            tower.filter(|tower| matches!(tower.len(), 2..=3))
        } else {
            Piece::from_letter(letter).map(|piece| vec![piece])
        };
        towers.push(tower?);
    }
    (!towers.is_empty()).then_some(towers)
}
