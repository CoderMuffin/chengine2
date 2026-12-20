use std::hash::{Hash, Hasher};

use super::*;

pub struct ExecutedMove {
    pub from: Square,
    pub to: Square,
    pub promoted: bool,
    pub delta_points: i32,
    pub taken: Option<Piece>,
    pub castle: CastleMoveInfo,
}

#[derive(Clone, Hash, PartialEq, Eq)]
pub struct CastleState {
    pub kingside: bool,
    pub queenside: bool,
}

impl CastleState {
    pub fn both() -> Self {
        Self {
            kingside: true,
            queenside: true,
        }
    }

    pub fn neither() -> Self {
        Self {
            kingside: false,
            queenside: false,
        }
    }

    pub fn from_fen(fen_both: &str, color: Color) -> Self {
        Self {
            kingside: fen_both.contains(color.case('k')),
            queenside: fen_both.contains(color.case('q')),
        }
    }

    pub fn fen(&self, color: Color) -> String {
        let mut result = String::new();

        if self.kingside {
            result.push(color.case('k'));
        }
        if self.queenside {
            result.push(color.case('q'));
        }

        result
    }
}

#[derive(Debug, Clone, Copy)]
pub enum CastleMoveInfo {
    Queenside,
    Kingside,
    None,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Board {
    pieces: [Option<Piece>; 64],
    castle_white: CastleState,
    castle_black: CastleState,
    en_passant_target: Option<Square>,
    pub to_move: Color,
    // derivable cache
    curr_points: i32,
    king_white: Square,
    king_black: Square,
    pub piece_count: u8,
}

impl Hash for Board {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.pieces.hash(state);
        self.castle_white.hash(state);
        self.castle_black.hash(state);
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

                piece_count += 1;
                pieces[square.i()] = Some(Piece::new(
                    char.to_ascii_lowercase(),
                    match char.is_uppercase() {
                        true => Color::White,
                        false => Color::Black,
                    },
                ));

                if char.to_ascii_lowercase() == 'k' {
                    match char.is_uppercase() {
                        true => {
                            king_white = Some(square);
                        }
                        false => {
                            king_black = Some(square);
                        }
                    }
                }

                index_x += 1;
            }
        }

        Ok(Self {
            curr_points: 0,
            pieces: pieces,
            king_white: king_white.expect("No white king on board!"),
            king_black: king_black.expect("No black king on board!"),
            castle_white: CastleState::from_fen(castling, Color::White),
            castle_black: CastleState::from_fen(castling, Color::Black),
            piece_count: piece_count,
            en_passant_target: match en_passant_target {
                "-" => None,
                t => Some(Square::new(t).ok_or("bad en passant square")?),
            },
            to_move: match to_move {
                "w" => Color::White,
                "b" => Color::Black,
                _ => return Err("bad to_move"),
            },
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
                    fen.push(piece.color.case(piece.id));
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
        fen += &self.castle_white.fen(Color::White);
        fen += &self.castle_black.fen(Color::Black);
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
                .is_some_and(|p| p.id == 'k' && p.color == color)
        );
        self.is_in_check(sq, color)
    }

    pub fn is_valid_move(&self, m: Move) -> bool {
        return self.is_color(m.from, self.to_move)
            && self.piece_at(m.from).is_some_and(|p| {
                let mut moves = Vec::new();
                p.get_pseudolegal_moves(&self, m.from, &mut moves);
                self.clone().filter_checks(&mut moves, self.to_move);
                println!("{moves:?}");
                moves.iter().any(|piece_move| piece_move.to == m.to)
            });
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
        let mut castle_data = CastleMoveInfo::None;

        //get value
        let (taken, mut delta_points) = match self.pieces[to.i()] {
            Some(taken) => {
                self.piece_count -= 1;
                (Some(taken), taken.points)
            }
            None => (None, 0),
        };

        let moved = self.pieces[from.i()].expect("no piece to move!");

        let mut promoted = false;
        if moved.id == 'p' {
            if ty
                == match moved.color {
                    Color::White => 7,
                    Color::Black => 0,
                }
            {
                let piece = Piece::new(promotion, moved.color);
                self.pieces[to.i()] = Some(piece);
                delta_points += piece.points;
                promoted = true;
            }
        }

        // castling
        if moved.id == 'k' {
            match moved.color {
                Color::White => {
                    self.king_white = to;
                    self.castle_white = CastleState::neither();
                }
                Color::Black => {
                    self.king_black = to;
                    self.castle_black = CastleState::neither();
                }
            }
            match tx as i8 - fx as i8 {
                2 => {
                    //kingside
                    self.pieces[Square::index(5, ty)] = self.pieces[Square::index(7, ty)];
                    self.pieces[Square::index(7, ty)] = None;
                    castle_data = CastleMoveInfo::Kingside;
                    delta_points += 3;
                }
                -2 => {
                    //queenside
                    self.pieces[Square::index(3, ty)] = self.pieces[Square::index(0, ty)];
                    self.pieces[Square::index(0, ty)] = None;
                    castle_data = CastleMoveInfo::Queenside;
                    delta_points += 2;
                }
                _ => {}
            }
        } else if moved.id == 'r' {
            if fx == 0 || fx == 7 {
                match moved.color {
                    Color::White => {
                        if tx == 0 {
                            self.castle_white.queenside = false;
                        } else {
                            self.castle_white.kingside = false;
                        }
                    }
                    Color::Black => {
                        if tx == 0 {
                            self.castle_black.queenside = false;
                        } else {
                            self.castle_black.kingside = false;
                        }
                    }
                }
            }
        }

        //move piece
        self.pieces[to.i()] = Some(moved);
        self.pieces[from.i()] = None;

        delta_points = moved.color.sign(delta_points);
        self.curr_points += delta_points;
        self.to_move = !self.to_move;

        ExecutedMove {
            from,
            to,
            delta_points,
            taken,
            promoted,
            castle: castle_data,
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
        }: &ExecutedMove,
    ) {
        let (_fx, fy) = from.xy();
        let moved = self.pieces[to.i()].as_mut().expect("no piece to move!");

        if taken.is_some() {
            self.piece_count += 1;
        }

        if moved.id == 'k' {
            match moved.color {
                Color::White => self.king_white = from,
                Color::Black => self.king_black = from,
            }
        }

        if promoted {
            self.pieces[from.i()] = Some(Piece::new('p', moved.color));
        } else {
            self.pieces[from.i()] = Some(*moved);
        }
        self.pieces[to.i()] = taken;

        match castle {
            CastleMoveInfo::Kingside => {
                self.pieces[Square::index(7, fy)] = self.pieces[Square::index(5, fy)];
                self.pieces[Square::index(5, fy)] = None;
            }
            CastleMoveInfo::Queenside => {
                self.pieces[Square::index(0, fy)] = self.pieces[Square::index(3, fy)];
                self.pieces[Square::index(3, fy)] = None;
            }
            CastleMoveInfo::None => {}
        }

        self.curr_points -= delta_points;
        self.to_move = !self.to_move;
    }

    pub fn get_pieces(&self, color: Color) -> Vec<(Square, Piece)> {
        let mut result = Vec::with_capacity(16);
        for (i, piece) in self.pieces.iter().enumerate() {
            if let Some(piece) = piece
                && piece.color == color
            {
                result.push((Square { index: i as u8 }, *piece));
            }
        }
        result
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

    pub fn can_castle(&self, color: Color) -> &CastleState {
        match color {
            Color::White => &self.castle_white,
            Color::Black => &self.castle_black,
        }
    }

    pub fn is_in_check(&self, square: Square, color: Color) -> bool {
        // rooks/bishops/queens
        for signs in &[
            (1i8, 0i8, 'r'),
            (-1, 0, 'r'),
            (0, -1, 'r'),
            (0, 1, 'r'),
            (1, 1, 'b'),
            (1, -1, 'b'),
            (-1, -1, 'b'),
            (-1, 1, 'b'),
        ] {
            for xy in 1i8.. {
                if let Some(dest) = square + (xy * signs.0, xy * signs.1) {
                    if let Some(piece) = self.piece_at(dest) {
                        if (piece.id == 'q' || piece.id == signs.2) && piece.color == !color {
                            return true;
                        } else if piece.id == 'k' && xy == 1 && piece.color == !color {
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
                    if piece.id == 'n' && piece.color != color {
                        return true;
                    }
                }
            }
        }

        // pawns
        if let Some(dest) = square + (-1, color.sign(1) as i8)
            && let Some(piece) = self.piece_at(dest)
            && piece.id == 'p'
            && piece.color == !color
        {
            return true;
        }
        if let Some(dest) = square + (1, color.sign(1) as i8)
            && let Some(piece) = self.piece_at(dest)
            && piece.id == 'p'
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
