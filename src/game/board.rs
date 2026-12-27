use std::hash::{Hash, Hasher};

use super::*;

#[derive(Debug)]
pub struct ExecutedMove {
    pub from: Square,
    pub to: Square,
    pub promoted: bool,
    pub delta_points: i32,
    pub taken: Option<Piece>,
    pub castle: CastleState,
    pub en_passant_target: Option<Square>,
    pub castle_direction: CastleDirection,
    pub was_en_passant: bool,
}

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct CastleState(pub(crate) u8);

impl CastleState {
    pub const NONE: u8 = 0b0000;
    pub const WHITE_KING: u8 = 0b0001;
    pub const WHITE_QUEEN: u8 = 0b0010;
    pub const BLACK_KING: u8 = 0b0100;
    pub const BLACK_QUEEN: u8 = 0b1000;
    pub const KING: u8 = Self::WHITE_KING | Self::BLACK_KING;
    pub const QUEEN: u8 = Self::WHITE_QUEEN | Self::BLACK_QUEEN;
    pub const WHITE: u8 = Self::WHITE_KING | Self::WHITE_QUEEN;
    pub const BLACK: u8 = Self::BLACK_KING | Self::BLACK_QUEEN;
    pub const ALL: u8 = Self::WHITE | Self::BLACK;

    pub const fn new(flag: u8) -> Self {
        Self(flag)
    }

    pub const fn set(&mut self, flag: u8) {
        self.0 |= flag;
    }

    pub const fn clear(&mut self, flag: u8) {
        self.0 &= !flag;
    }

    pub const fn get(&self, flag: u8) -> bool {
        self.0 & flag != 0
    }

    pub fn from_fen(fen: &str) -> Self {
        Self::new(
            (fen.contains('K') as u8 * Self::WHITE_KING)
                | (fen.contains('Q') as u8 * Self::WHITE_QUEEN)
                | (fen.contains('k') as u8 * Self::BLACK_KING)
                | (fen.contains('q') as u8 * Self::BLACK_QUEEN),
        )
    }

    pub fn fen(&self) -> String {
        let mut result = String::new();

        if self.get(Self::WHITE_KING) {
            result.push('K');
        }
        if self.get(Self::WHITE_QUEEN) {
            result.push('Q');
        }
        if self.get(Self::BLACK_KING) {
            result.push('k');
        }
        if self.get(Self::BLACK_QUEEN) {
            result.push('q');
        }

        if result.is_empty() {
            "-".into()
        } else {
            result
        }
    }

    pub const fn color(color: Color) -> u8 {
        match color {
            Color::White => CastleState::WHITE,
            Color::Black => CastleState::BLACK,
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum CastleDirection {
    Kingside,
    Queenside,
    None,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Board {
    pieces: [Option<Piece>; 64],
    pub castle: CastleState,
    pub en_passant_target: Option<Square>,
    pub to_move: Color,
    // derivable cache
    curr_points: i32,
    king_white: Square,
    king_black: Square,
    pub piece_count: u8,
    pub zobrist_key: u64,
}

impl Hash for Board {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.zobrist_key.hash(state);
        self.en_passant_target.hash(state);
    }
}

impl Board {
    pub fn new() -> Board {
        Self::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR_w_KQkq_-_0_1").unwrap()
    }

    pub fn from_fen(fen: &str) -> Result<Self, &'static str> {
        let mut pieces = [None; 64];
        let mut piece_count = 0;
        let mut zobrist_key = 0;

        let mut king_white = None;
        let mut king_black = None;

        let [
            board,
            to_move,
            castling,
            en_passant_target,
            _halfmove,
            _fullmove,
        ] = fen.split(&[' ', '_'][..]).collect::<Vec<_>>()[..]
        else {
            return Err("bad ' '/'_' format");
        };

        for (index_y_inv, line) in board.split('/').enumerate() {
            let mut index_x = 0;
            let index_y = 7 - index_y_inv as u8;

            for char in line.chars() {
                if let Some(skip) = char.to_digit(10) {
                    index_x += skip as u8;
                    continue;
                }

                let square: Square = (index_x, index_y).into();
                let piece = Piece::new(
                    PieceKind::new(char.to_ascii_lowercase()).ok_or("bad piece char")?,
                    match char.is_uppercase() {
                        true => Color::White,
                        false => Color::Black,
                    },
                );

                piece_count += 1;
                pieces[square.i()] = Some(piece);
                zobrist_key ^= zobrist::piece(piece, square.i());

                if piece.kind == PieceKind::King {
                    match char.is_uppercase() {
                        true => king_white = Some(square),
                        false => king_black = Some(square),
                    }
                }

                index_x += 1;
            }
        }

        let castle_state = CastleState::from_fen(castling);
        let to_move = match to_move {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err("bad to_move"),
        };

        zobrist_key ^= zobrist::castle_state(castle_state);
        if to_move == Color::Black {
            zobrist_key ^= zobrist::MOVE;
        }

        Ok(Self {
            curr_points: 0,
            pieces: pieces,
            king_white: king_white.ok_or("no white king on board")?,
            king_black: king_black.ok_or("no black king on board")?,
            castle: castle_state,
            piece_count: piece_count,
            en_passant_target: match en_passant_target {
                "-" => None,
                t => Some(Square::new(t).ok_or("bad en passant square")?),
            },
            to_move,
            zobrist_key,
        })
    }

    pub fn fen(&self) -> String {
        let mut empty: u8 = 0;
        let mut fen: String = String::new();
        for y in (0..8).rev() {
            for x in 0..8 {
                if let Some(piece) = self.piece_at((x, y).into()) {
                    if empty != 0 {
                        fen += &empty.to_string();
                        empty = 0;
                    }
                    fen.push(piece.color.case(piece.kind.char()));
                } else {
                    empty += 1;
                }
            }
            if empty != 0 {
                fen += &empty.to_string();
                empty = 0;
            }
            if y != 0 {
                fen.push('/');
            }
        }
        fen.push('_');
        fen.push(self.to_move.char());
        fen.push('_');
        fen += &self.castle.fen();
        fen.push('_');
        fen += &self.en_passant_target.map_or("-".into(), |s| s.disp());
        fen += "_0_1";
        fen
    }

    pub fn piece_at(&self, square: Square) -> Option<Piece> {
        self.pieces[square.i()]
    }

    pub fn occupied(&self, square: Square) -> bool {
        self.pieces[square.i()].is_some()
    }

    pub fn is_color(&self, square: Square, color: Color) -> bool {
        match self.piece_at(square) {
            Some(piece) => piece.color == color,
            None => false,
        }
    }

    pub fn king_in_check(&self, color: Color) -> bool {
        let sq = match color {
            Color::White => self.king_white,
            Color::Black => self.king_black,
        };
        debug_assert!(
            self.piece_at(sq)
                .is_some_and(|p| p.kind == PieceKind::King && p.color == color)
        );
        self.is_in_check(sq, color)
    }

    pub fn is_valid_move(&self, m: Move) -> bool {
        return self.is_color(m.from, self.to_move)
            && self.piece_at(m.from).is_some_and(|p| {
                let mut moves = Vec::new();
                p.get_pseudolegal_moves(&self, m.from, &mut moves);
                self.clone().filter_checks(&mut moves, self.to_move);
                moves.iter().any(|piece_move| piece_move.to == m.to)
            });
    }

    #[inline]
    pub fn set_piece(&mut self, index: usize, piece: Option<Piece>) {
        let old = self.pieces[index];
        self.zobrist_key ^= old.map_or(0, |p| zobrist::piece(p, index));
        self.zobrist_key ^= piece.map_or(0, |p| zobrist::piece(p, index));
        self.pieces[index] = piece;
    }

    pub fn do_move(
        &mut self,
        Move {
            from,
            to,
            promotion,
        }: Move,
    ) -> ExecutedMove {
        let (fx, fy) = from.xy();
        let (tx, ty) = to.xy();
        let old_castle = self.castle;
        let old_en_passant_target = self.en_passant_target;
        let mut castle_direction = CastleDirection::None;
        let mut moved = self.pieces[from.i()].expect("no piece to move!");

        let was_en_passant = moved.kind == PieceKind::Pawn && self.en_passant_target == Some(to);

        let taken_i = if was_en_passant {
            Square::index(tx, fy)
        } else {
            to.i()
        };

        //get value
        let (taken, mut delta_points) = match self.pieces[taken_i] {
            Some(taken) => {
                self.piece_count -= 1;
                (Some(taken), taken.points)
            }
            None => (None, 0),
        };

        self.en_passant_target = None;

        // castling
        if moved.kind == PieceKind::King {
            match moved.color {
                Color::White => {
                    self.king_white = to;
                    self.castle.clear(CastleState::WHITE);
                }
                Color::Black => {
                    self.king_black = to;
                    self.castle.clear(CastleState::BLACK);
                }
            }
            match tx as i8 - fx as i8 {
                2 => {
                    //kingside
                    self.set_piece(Square::index(5, ty), self.pieces[Square::index(7, ty)]);
                    self.set_piece(Square::index(7, ty), None);
                    castle_direction = CastleDirection::Kingside;
                    delta_points += 3;
                }
                -2 => {
                    //queenside
                    self.set_piece(Square::index(3, ty), self.pieces[Square::index(0, ty)]);
                    self.set_piece(Square::index(0, ty), None);
                    castle_direction = CastleDirection::Queenside;
                    delta_points += 2;
                }
                _ => {}
            }
        } else if moved.kind == PieceKind::Rook {
            let back_rank = match moved.color {
                Color::White => 0,
                Color::Black => 7,
            };
            if (fx == 0 || fx == 7) && fy == back_rank {
                self.castle.clear(
                    CastleState::color(moved.color)
                        & match fx {
                            0 => CastleState::QUEEN,
                            7 | _ => CastleState::KING,
                        },
                )
            }
        }

        self.zobrist_key ^= zobrist::castle_state(old_castle) ^ zobrist::castle_state(self.castle);

        let mut promoted = false;
        if moved.kind == PieceKind::Pawn {
            let their_back_rank = match moved.color {
                Color::White => 7,
                Color::Black => 0,
            };
            if ty == their_back_rank {
                moved = Piece::new(promotion, moved.color);
                delta_points += moved.points;
                promoted = true;
            }

            if ty > fy && ty - fy == 2 {
                self.en_passant_target = Some((fx, fy + 1).into());
            } else if ty < fy && fy - ty == 2 {
                self.en_passant_target = Some((fx, fy - 1).into());
            }
        }

        self.set_piece(taken_i, None);
        self.set_piece(to.i(), Some(moved));
        self.set_piece(from.i(), None);

        delta_points = moved.color.sign(delta_points);
        self.curr_points += delta_points;
        self.to_move = !self.to_move;
        self.zobrist_key ^= zobrist::MOVE;

        ExecutedMove {
            from,
            to,
            delta_points,
            taken,
            promoted,
            castle: old_castle,
            castle_direction,
            en_passant_target: old_en_passant_target,
            was_en_passant,
        }
    }

    pub fn undo_move(
        &mut self,
        &ExecutedMove {
            from,
            to,
            delta_points,
            taken,
            promoted,
            castle,
            castle_direction,
            en_passant_target,
            was_en_passant,
        }: &ExecutedMove,
    ) {
        let (_fx, fy) = from.xy();
        let (tx, ty) = to.xy();
        let taken_i = if was_en_passant {
            Square::index(
                tx as u8,
                (ty as i8 + taken.unwrap().color.sign(1) as i8) as u8,
            )
        } else {
            to.i()
        };

        let mut moved = self.pieces[to.i()].expect("no piece to move!");
        if promoted {
            moved = Piece::new(PieceKind::Pawn, moved.color);
        }

        if taken.is_some() {
            self.piece_count += 1;
        }

        if moved.kind == PieceKind::King {
            match moved.color {
                Color::White => self.king_white = from,
                Color::Black => self.king_black = from,
            }
        }

        self.set_piece(from.i(), Some(moved));
        self.set_piece(to.i(), None);
        self.set_piece(taken_i, taken);

        match castle_direction {
            CastleDirection::Kingside => {
                self.set_piece(Square::index(7, fy), self.pieces[Square::index(5, fy)]);
                self.set_piece(Square::index(5, fy), None);
            }
            CastleDirection::Queenside => {
                self.set_piece(Square::index(0, fy), self.pieces[Square::index(3, fy)]);
                self.set_piece(Square::index(3, fy), None);
            }
            CastleDirection::None => {}
        }

        self.zobrist_key ^= zobrist::castle_state(self.castle) ^ zobrist::castle_state(castle);

        self.castle = castle;
        self.en_passant_target = en_passant_target;
        self.curr_points -= delta_points;
        self.to_move = !self.to_move;
        self.zobrist_key ^= zobrist::MOVE;
    }

    pub fn get_pieces(&self, color: Color) -> impl Iterator<Item = (Square, Piece)> {
        self.pieces
            .iter()
            .enumerate()
            .filter_map(move |(i, piece)| {
                piece.and_then(|p| (p.color == color).then_some((Square { index: i as u8 }, p)))
            })
    }

    pub fn filter_checks(&mut self, moves: &mut Vec<Move>, color: Color) {
        moves.retain(move |m| {
            let em = self.do_move(*m);
            let result = !self.king_in_check(color);
            self.undo_move(&em);
            result
        });
    }

    pub fn get_pseudolegal_moves(&mut self) -> Vec<Move> {
        let mut moves = Vec::new();
        for (pos, piece) in self.get_pieces(self.to_move) {
            piece.get_pseudolegal_moves(self, pos, &mut moves);
        }
        self.filter_checks(&mut moves, self.to_move);
        moves
    }

    pub fn is_in_check(&self, square: Square, color: Color) -> bool {
        // rooks/bishops/queens
        for signs in &[
            (1i8, 0i8, PieceKind::Rook),
            (-1, 0, PieceKind::Rook),
            (0, -1, PieceKind::Rook),
            (0, 1, PieceKind::Rook),
            (1, 1, PieceKind::Bishop),
            (1, -1, PieceKind::Bishop),
            (-1, -1, PieceKind::Bishop),
            (-1, 1, PieceKind::Bishop),
        ] {
            for xy in 1i8.. {
                if let Some(dest) = square + (xy * signs.0, xy * signs.1) {
                    if let Some(piece) = self.piece_at(dest) {
                        if (piece.kind == PieceKind::Queen || piece.kind == signs.2)
                            && piece.color == !color
                        {
                            return true;
                        } else if piece.kind == PieceKind::King && xy == 1 && piece.color == !color
                        {
                            return true;
                        } else {
                            break;
                        }
                    }
                } else {
                    break;
                }
            }
        }

        // knights
        for &jump in &[
            (1, 2),
            (-1, 2),
            (1, -2),
            (-1, -2),
            (2, 1),
            (-2, 1),
            (2, -1),
            (-2, -1),
        ] {
            if let Some(dest) = square + jump {
                if let Some(piece) = self.piece_at(dest) {
                    if piece.kind == PieceKind::Knight && piece.color == !color {
                        return true;
                    }
                }
            }
        }

        // pawns
        if let Some(dest) = square + (-1, color.sign(1) as i8)
            && let Some(piece) = self.piece_at(dest)
            && piece.kind == PieceKind::Pawn
            && piece.color == !color
        {
            return true;
        }
        if let Some(dest) = square + (1, color.sign(1) as i8)
            && let Some(piece) = self.piece_at(dest)
            && piece.kind == PieceKind::Pawn
            && piece.color == !color
        {
            return true;
        }

        return false;
    }

    pub fn is_game_over(&mut self) -> Option<GameResult> {
        // optimise me!
        if self.get_pseudolegal_moves().len() == 0 {
            Some(match self.king_in_check(self.to_move) {
                true => GameResult::Checkmate,
                false => GameResult::Stalemate,
            })
        } else {
            None
        }
    }

    pub fn eval(&mut self) -> i32 {
        match self.is_game_over() {
            Some(GameResult::Checkmate) => return -CHECKMATE,
            Some(GameResult::Stalemate) => return 0,
            None => self.to_move.sign(self.curr_points),
        }
    }
}

pub enum GameResult {
    Checkmate,
    Stalemate,
}
