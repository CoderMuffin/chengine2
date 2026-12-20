use rapidhash::RapidHashMap;

use super::game::*;

//pub mod opening;
pub mod endgame;

pub struct Computer {
    transpositions: RapidHashMap<Board, (u8, (i32, Option<Move>))>,
}

impl Computer {
    pub fn new() -> Self {
        Self {
            transpositions: RapidHashMap::default(),
        }
    }

    fn quiescence(&mut self, board: &mut Board, mut alpha: i32, beta: i32) -> i32 {
        let stand_pat = board.eval();
        if stand_pat >= beta {
            return beta;
        }
        if stand_pat > alpha {
            alpha = stand_pat;
        }

        let moves = board.get_pseudolegal_moves();

        for m in moves {
            if !board.occupied(m.to) {
                continue;
            }

            let em = board.do_move(m);
            let score = -self.quiescence(board, -beta, -alpha);
            board.undo_move(&em);

            if score >= beta {
                alpha = beta;
                break;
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

    fn query_cache(&self, board: &Board, depth: u8) -> Option<(i32, Option<Move>)> {
        self.transpositions
            .get(board)
            .and_then(|&(d, best)| (d >= depth).then_some(best))
    }

    fn update_cache(&mut self, board: &Board, depth: u8, best: (i32, Option<Move>)) {
        self.transpositions
            .entry(board.clone())
            .and_modify(|e| {
                if depth > e.0 {
                    *e = (depth, best);
                }
            })
            .or_insert((depth, best));
    }

    fn negamax(
        &mut self,
        board: &mut Board,
        mut alpha: i32,
        beta: i32,
        depth: u8,
    ) -> (i32, Option<Move>) {
        let mut best = (-CHECKMATE, None);
        if let Some(best) = self.query_cache(&board, depth) {
            return best;
        }

        let mut moves = board.get_pseudolegal_moves();
        moves.sort_by(|a, b| Self::move_sort(&board, a, b));

        for m in moves {
            let em = board.do_move(m);

            let score = if depth > 0 {
                -self.negamax(board, -beta, -alpha, depth - 1).0
            } else {
                -self.quiescence(board, -beta, -alpha)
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

        self.update_cache(&board, depth, best);

        return best;
    }

    pub fn get_move(&mut self, board: &mut Board, depth: u8) -> Option<(i32, Move)> {
        if board.piece_count <= 5 {
            return Some(endgame::probe_tablebase(board).expect("Communication error"));
        }

        // if let Some(opening_move) = opening::query_book(board) {
        //     return Some((CHECKMATE, opening_move));
        // }

        let old_board = board.clone();
        if let (eval, Some(m)) = self.negamax(board, -CHECKMATE, CHECKMATE, depth) {
            debug_assert!(old_board == *board, "{} == {}", old_board.fen(), board.fen());
            println!("cpu move cache size {}", self.transpositions.len());
            Some((eval, m))
        } else {
            None
        }
    }
}
