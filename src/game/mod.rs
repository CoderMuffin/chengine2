pub const CHECKMATE: i32 = i32::MAX; // safe to negate

mod board;
mod piece;
mod r#move;
mod square;
pub mod zobrist;

#[derive(Clone, Copy, PartialEq, Debug, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

impl std::ops::Not for Color {
    type Output = Self;
    fn not(self) -> Self::Output {
        match self {
            Color::Black => Color::White,
            Color::White => Color::Black,
        }
    }
}

impl Color {
    pub fn sign(&self, points: i32) -> i32 {
        match self {
            Color::White => points,
            Color::Black => -points,
        }
    }

    pub fn case(&self, c: char) -> char {
        match self {
            Color::White => c.to_ascii_uppercase(),
            Color::Black => c.to_ascii_lowercase(),
        }
    }

    pub fn char(&self) -> char {
        match self {
            Color::White => 'w',
            Color::Black => 'b'
        }
    }
}

pub use {board::*, piece::*, r#move::*, square::*};
