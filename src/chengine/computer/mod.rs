use super::game::*;

//pub mod opening;
pub mod endgame;

pub struct Computer {}

impl Computer {
    pub fn quiescence(board: &mut Board, curr_color: Color, mut alpha: i32, beta: i32) -> i32 {
        let stand_pat = board.eval(curr_color);
        if stand_pat >= beta {
            return beta;
        }
        if alpha < stand_pat {
            alpha = stand_pat;
        }

        for m in board.get_moves(curr_color) {
            let em = board.do_move(m);
            let score = -Self::quiescence(board, !curr_color, -beta, -alpha);
            board.undo_move(&em);

            if score >= beta {
                return beta;
            }
            if score > alpha {
                alpha = score;
            }
        }
        return alpha;
    }

    pub fn move_sort(board: &Board, a: &Move, b: &Move) -> std::cmp::Ordering {
        board
            .piece_at(b.to)
            .map_or(0, |p| p.points)
            .partial_cmp(&board.piece_at(a.to).map_or(0, |p| p.points))
            .unwrap()
    }

    pub fn negamax(
        board: &mut Board,
        curr_color: Color,
        mut alpha: i32,
        beta: i32,
        depth: u8,
    ) -> (i32, Option<Move>) {
        let mut best = (-CHECKMATE, None);
        let mut moves = board.get_moves(curr_color);
        moves.sort_by(|a, b| Self::move_sort(board, a, b));

        for m in moves {
            let em = board.do_move(m);

            let score = if depth > 0 {
                -Self::negamax(board, !curr_color, -beta, -alpha, depth - 1).0
            } else {
                //-board.eval(!curr_color)
                -Self::quiescence(board, !curr_color, -beta, -alpha)
            };
            if score > best.0 {
                best = (score, Some(m));
            }

            board.undo_move(&em);

            if best.0 > alpha {
                alpha = best.0;
                if alpha >= beta {
                    break;
                }
            }
        }

        return best;
    }

    pub fn get_move(board: &Board, color: Color, depth: u8) -> Option<(i32, Move)> {
        if board.piece_count <= 5 {
            return Some(endgame::probe_tablebase(board, color).expect("Communication error"));
        }

        // if let Some(opening_move) = opening::query_book(board) {
        //     return Some((CHECKMATE, opening_move));
        // }

        if let (eval, Some(m)) = Self::negamax(&mut board.clone(), color, -CHECKMATE, CHECKMATE, depth) {
            Some((eval, m))
        } else {
            None
        }
    }
}
