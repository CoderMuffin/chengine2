use super::*;

mod values;

#[inline]
pub const fn piece(piece: Piece, index: usize) -> u64 {
    values::PIECE[(index * 6 * 2) + (piece.color as usize * 6) + (piece.kind as usize)]
}

#[inline]
pub fn castle_state(castling: CastleState) -> u64 {
    values::CASTLE[castling.0 as usize]
}

pub use values::MOVE;
