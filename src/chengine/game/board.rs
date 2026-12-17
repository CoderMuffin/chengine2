use super::*;

pub struct ExecutedMove {
    pub from: Square,
    pub to: Square,
    pub promoted: bool,
    pub points: i32,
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
}

#[derive(Debug, Clone, Copy)]
pub enum CastleMoveInfo {
    Queenside,
    Kingside,
    None,
}

#[derive(Clone, Hash, PartialEq, Eq)]
pub struct Board {
    pieces: [Option<Piece>; 64],
    curr_points: i32,
    king_white: Square,
    king_black: Square,
    pub piece_count: u8,
    castle_white: CastleState,
    castle_black: CastleState,
}

impl Board {
    pub fn new() -> Board {
        Self::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR")
    }

    #[allow(dead_code)]
    pub fn from(pieces: [Option<Piece>; 64], king_white: Square, king_black: Square) -> Board {
        Board {
            curr_points: 0,
            pieces: pieces,
            king_white: king_white,
            king_black: king_black,
            castle_white: CastleState::neither(),
            castle_black: CastleState::neither(),
            piece_count: pieces.into_iter().fold(0, |a, b| {
                a + match b {
                    Some(_) => 1,
                    None => 0,
                }
            }),
        }
    }

    pub fn from_fen(fen: &str) -> Self {
        let mut pieces = [None; 64];
        let mut piece_count = 0;

        let mut king_white = None;
        let mut king_black = None;
        for (index_y_inv, line) in fen.split("/").enumerate() {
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
        Self {
            curr_points: 0,
            pieces: pieces,
            king_white: king_white.expect("No white king on board!"),
            king_black: king_black.expect("No black king on board!"),
            castle_white: CastleState::both(),
            castle_black: CastleState::both(),
            piece_count: piece_count,
        }
    }

    pub fn fen(&self, who_to_move: Color) -> String {
        let mut empty: u8 = 0;
        let mut fen: String = String::new();
        for y in (0..8).rev() {
            for x in 0..8 {
                if let Some(piece) = self.piece_at((x, y).into()) {
                    if empty != 0 {
                        fen += &empty.to_string();
                        empty = 0;
                    }
                    fen.push(match piece.color {
                        Color::White => piece.id.to_ascii_uppercase(),
                        Color::Black => piece.id,
                    });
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
        fen += "_";
        fen += match who_to_move {
            Color::White => "w",
            Color::Black => "b",
        };
        fen += "_-_-_0_1";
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
        debug_assert!(self
            .piece_at(sq)
            .is_some_and(|p| p.id == 'k' && p.color == color));
        self.is_in_check(sq, color)
    }

    pub fn do_move(&mut self, Move { from, to, promotion }: Move) -> ExecutedMove {
        let (fx, fy) = from.xy();
        let (tx, ty) = to.xy();
        let mut castle_data = CastleMoveInfo::None;

        //get value
        let (taken, mut points) = match self.pieces[to.i()] {
            Some(taken) => {
                self.piece_count -= 1;
                (Some(taken), taken.points)
            }
            None => (None, 0),
        };

        let mut moved = self.pieces[from.i()].expect("no piece to move!");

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
                points += piece.points;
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
                    points += 3;
                }
                -2 => {
                    //queenside
                    self.pieces[Square::index(3, ty)] = self.pieces[Square::index(0, ty)];
                    self.pieces[Square::index(0, ty)] = None;
                    castle_data = CastleMoveInfo::Queenside;
                    points += 2;
                }
                _ => {}
            }
        } else if moved.id == 'p' {
            let incr = (fy as i32 - ty as i32).abs();
            moved.points += incr;
            points += incr;
        } else if moved.id == 'n' {
            let mut incr = 3;
            if ty == 0 || ty == 7 {
                incr -= 3;
            }
            if tx == 0 || tx == 7 {
                incr -= 3;
            }
            //println!("incr {} old {}", incr, (moved.points - Piece::VALUE_KNIGHT));
            points += incr - (moved.points - Piece::VALUE_KNIGHT);
            moved.points = Piece::VALUE_KNIGHT + incr;
        } else if moved.id == 'r' {
            if tx == 0 || tx == 7 {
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
                            self.castle_white.queenside = false;
                        } else {
                            self.castle_white.kingside = false;
                        }
                    }
                }
            }
        }

        //move piece
        self.pieces[to.i()] = Some(moved);
        self.pieces[from.i()] = None;

        self.curr_points += moved.color.sign(points);

        ExecutedMove {
            from,
            to,
            points,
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
            points,
            taken,
            promoted,
            castle,
        }: &ExecutedMove,
    ) {
        let (fx, fy) = from.xy();
        let (_tx, ty) = to.xy();
        let moved = self.pieces[to.i()].as_mut().expect("no piece to move!");

        if taken.is_some() {
            self.piece_count += 1;
        }

        if moved.id == 'k' {
            match moved.color {
                Color::White => self.king_white = from,
                Color::Black => self.king_black = from,
            }
        } else if moved.id == 'n' {
            let mut incr = 3;
            if fy == 0 || fy == 7 {
                incr -= 3;
            }
            if fx == 0 || fx == 7 {
                incr -= 3;
            }
            //println!("incr {} old {}", incr, (moved.points - Piece::VALUE_KNIGHT));
            //points += incr - (moved.points - Piece::VALUE_KNIGHT);
            moved.points = Piece::VALUE_KNIGHT + incr;
        } else if moved.id == 'p' {
            moved.points -= (fy as i32 - ty as i32).abs()
        }

        if promoted {
            self.pieces[from.i()] = Some(Piece::new('p', moved.color))
        } else {
            self.pieces[from.i()] = Some(*moved);
        }
        self.pieces[to.i()] = taken;

        // no need to influence points here - they are stored in points var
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
        self.curr_points -= points;
    }

    pub fn get_pieces(&self, color: Color) -> Vec<(Square, Piece)> {
        let mut result = Vec::with_capacity(16);
        for (i, piece) in self.pieces.iter().enumerate() {
            if let Some(piece) = piece && piece.color == color {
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

    pub fn get_moves(&mut self, color: Color) -> Vec<Move> {
        let mut moves = Vec::new();
        for (pos, piece) in self.get_pieces(color) {
            piece.get_moves(self, pos, &mut moves);
        }
        self.filter_checks(&mut moves, color);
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
        if color == Color::Black {
            if let Some(dest) = square + (-1, -1) {
                if let Some(piece) = self.piece_at(dest) {
                    if piece.id == 'p' && piece.color == Color::White {
                        return true;
                    }
                }
            }
            if let Some(dest) = square + (1, -1) {
                if let Some(piece) = self.piece_at(dest) {
                    if piece.id == 'p' && piece.color == Color::White {
                        return true;
                    }
                }
            }
        } else if color == Color::White {
            if let Some(dest) = square + (-1, 1) {
                if let Some(piece) = self.piece_at(dest) {
                    if piece.id == 'p' && piece.color == Color::Black {
                        return true;
                    }
                }
            }
            if let Some(dest) = square + (1, 1) {
                if let Some(piece) = self.piece_at(dest) {
                    if piece.id == 'p' && piece.color == Color::Black {
                        return true;
                    }
                }
            }
        }
        return false;
    }

    pub fn is_in_checkmate(&mut self, color: Color) -> bool {
        if !self.king_in_check(color) {
            return false;
        }
        self.get_moves(color).len() == 0
    }

    pub fn eval(&mut self, color: Color) -> i32 {
        if self.is_in_checkmate(!color) {
            CHECKMATE
        } else if self.is_in_checkmate(color) {
            -CHECKMATE
        } else {
            color.sign(self.curr_points)
        }
    }
}
