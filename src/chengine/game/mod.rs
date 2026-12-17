pub const CHECKMATE: i32 = i32::MAX; // safe to negate

mod board;
mod piece;
mod r#move;
mod square;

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
}

pub use {board::*, piece::*, r#move::*, square::*};
