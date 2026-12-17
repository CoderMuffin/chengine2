use super::*;

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub struct Piece {
    pub id: char,
    pub points: i32,
    pub color: Color,
}

impl Piece {
    pub const VALUE_KING: i32 = 99999;
    pub const VALUE_QUEEN: i32 = 850;
    pub const VALUE_ROOK: i32 = 500;
    pub const VALUE_BISHOP: i32 = 350;
    pub const VALUE_KNIGHT: i32 = 300;
    pub const VALUE_PAWN: i32 = 100;

    pub fn new(id: char, color: Color) -> Piece {
        Piece {
            id: id,
            color: color,
            points: match id {
                'k' => Self::VALUE_KING,
                'q' => Self::VALUE_QUEEN,
                'r' => Self::VALUE_ROOK,
                'b' => Self::VALUE_BISHOP,
                'n' => Self::VALUE_KNIGHT,
                'p' => Self::VALUE_PAWN,
                _ => panic!("Invalid piece '{}'", id),
            },
        }
    }

    pub fn get_moves(&self, board: &Board, from: Square, moves: &mut Vec<Move>) {
        let pawn_dir = self.color.sign(1) as i8;
        if self.id == 'p' {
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
            if let Some(dest) = from + (1, pawn_dir) && board.is_color(dest, !self.color) {
                moves.push(Move::new(from, dest));
            }
            if let Some(dest) = from + (-1, pawn_dir) && board.is_color(dest, !self.color) {
                moves.push(Move::new(from, dest));
            }
        } else if self.id == 'n' {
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
                if let Some(dest) = from + square {
                    if !board.is_color(dest, self.color) {
                        moves.push(Move::new(from, dest));
                    }
                }
            }
        } else if self.id == 'b' {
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
        } else if self.id == 'r' {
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
        } else if self.id == 'q' {
            for signs in [
                (1i8, 0i8),
                (-1, 0),
                (0, -1),
                (0, 1),
                (1, 1),
                (1, -1),
                (-1, -1),
                (-1, 1),
            ] {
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
        } else if self.id == 'k' {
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
                if let Some(dest) = from + dir {
                    if !board.is_color(dest, self.color) {
                        moves.push(Move::new(from, dest));
                    }
                }
            }

            if !board.is_in_check(from, self.color) {
                let castle_info = board.can_castle(self.color);

                if castle_info.kingside {
                    let mut can_castle = true;
                    println!("{:?} {:?}", board.fen(Color::White), from);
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

                if castle_info.queenside {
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
