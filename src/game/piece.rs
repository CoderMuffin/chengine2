use super::*;

#[repr(u8)]
#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub enum PieceKind {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

impl PieceKind {
    pub const fn new(id: char) -> Option<Self> {
        Some(match id.to_ascii_lowercase() {
            'k' => Self::King,
            'q' => Self::Queen,
            'r' => Self::Rook,
            'b' => Self::Bishop,
            'n' => Self::Knight,
            'p' => Self::Pawn,
            _ => return None,
        })
    }

    pub const fn char(&self) -> char {
        match self {
            Self::King => 'k',
            Self::Queen => 'q',
            Self::Rook => 'r',
            Self::Bishop => 'b',
            Self::Knight => 'n',
            Self::Pawn => 'p',
        }
    }
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub struct Piece {
    pub points: i32,
    pub kind: PieceKind,
    pub color: Color,
}

impl Piece {
    pub const VALUE_KING: i32 = 10000;
    pub const VALUE_QUEEN: i32 = 850;
    pub const VALUE_ROOK: i32 = 500;
    pub const VALUE_BISHOP: i32 = 350;
    pub const VALUE_KNIGHT: i32 = 300;
    pub const VALUE_PAWN: i32 = 100;

    pub fn new(kind: PieceKind, color: Color) -> Piece {
        Piece {
            kind,
            color,
            points: match kind {
                PieceKind::King => Self::VALUE_KING,
                PieceKind::Queen => Self::VALUE_QUEEN,
                PieceKind::Rook => Self::VALUE_ROOK,
                PieceKind::Bishop => Self::VALUE_BISHOP,
                PieceKind::Knight => Self::VALUE_KNIGHT,
                PieceKind::Pawn => Self::VALUE_PAWN,
            },
        }
    }

    pub fn get_pseudolegal_moves(&self, board: &Board, from: Square, moves: &mut Vec<Move>) {
        let pawn_dir = self.color.sign(1) as i8;
        if self.kind == PieceKind::Pawn {
            if let Some(dest) = from + (0, pawn_dir) {
                if !board.occupied(dest) {
                    moves.push(Move::new(from, dest));

                    let start_y = if self.color == Color::White { 1 } else { 6 };
                    let dest_double = dest + (0, pawn_dir);
                    if from.xy().1 == start_y && !board.occupied(dest_double.unwrap()) {
                        moves.push(Move::new(from, dest_double.unwrap()));
                    }
                }
            }
            if let Some(dest) = from + (1, pawn_dir)
                && (board.en_passant_target == Some(dest) || board.is_color(dest, !self.color))
            {
                moves.push(Move::new(from, dest));
            }
            if let Some(dest) = from + (-1, pawn_dir)
                && (board.en_passant_target == Some(dest) || board.is_color(dest, !self.color))
            {
                moves.push(Move::new(from, dest));
            }
        } else if self.kind == PieceKind::Knight {
            for square in [
                (1, 2),
                (-1, 2),
                (1, -2),
                (-1, -2),
                (2, 1),
                (-2, 1),
                (2, -1),
                (-2, -1),
            ] {
                if let Some(dest) = from + square
                    && !board.is_color(dest, self.color)
                {
                    moves.push(Move::new(from, dest));
                }
            }
        } else if self.kind == PieceKind::Bishop || self.kind == PieceKind::Queen {
            for signs in [(1i8, 1i8), (1, -1), (-1, -1), (-1, 1)] {
                for xy in 1i8.. {
                    if let Some(dest) = from + (xy * signs.0, xy * signs.1) {
                        if !board.occupied(dest) {
                            moves.push(Move::new(from, dest));
                        } else {
                            if board.is_color(dest, !self.color) {
                                moves.push(Move::new(from, dest))
                            }
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
        } else if self.kind == PieceKind::Rook || self.kind == PieceKind::Queen {
            for signs in [(1i8, 0i8), (-1, 0), (0, -1), (0, 1)] {
                for xy in 1i8.. {
                    if let Some(dest) = from + (xy * signs.0, xy * signs.1) {
                        if !board.occupied(dest) {
                            moves.push(Move::new(from, dest));
                        } else {
                            if board.is_color(dest, !self.color) {
                                moves.push(Move::new(from, dest))
                            }
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
        } else if self.kind == PieceKind::King {
            for dir in [
                (1i8, 0i8),
                (-1, 0),
                (0, -1),
                (0, 1),
                (1, 1),
                (1, -1),
                (-1, -1),
                (-1, 1),
            ] {
                if let Some(dest) = from + dir
                    && !board.is_color(dest, self.color)
                {
                    moves.push(Move::new(from, dest));
                }
            }

            if !board.is_in_check(from, self.color) {
                if board
                    .castle
                    .get(CastleState::color(self.color) & CastleState::KING)
                {
                    let mut can_castle = true;
                    let dest = (from + (-2, 0)).unwrap();
                    for sq in [(from + (-1, 0)).unwrap(), dest] {
                        if board.occupied(sq) || board.is_in_check(sq, self.color) {
                            can_castle = false;
                            break;
                        }
                    }
                    if can_castle {
                        moves.push(Move::new(from, dest));
                    }
                }

                if board
                    .castle
                    .get(CastleState::color(self.color) & CastleState::QUEEN)
                {
                    let mut can_castle = true;
                    let dest = (from + (2, 0)).unwrap();
                    for sq in [(from + (1, 0)).unwrap(), dest] {
                        if board.occupied(sq) || board.is_in_check(sq, self.color) {
                            can_castle = false;
                            break;
                        }
                    }
                    if can_castle {
                        moves.push(Move::new(from, dest));
                    }
                }
            }
        }
    }
}
