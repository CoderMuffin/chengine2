use rapidhash::RapidHashMap;

use super::game::*;

//pub mod opening;
pub mod endgame;

pub struct Computer {
    transpositions: RapidHashMap<ColoredBoard, (u8, (i32, Option<Move>))>,
}

#[derive(Eq, PartialEq, Clone, Hash)]
struct ColoredBoard {
    board: Board,
    color: Color,
}

impl Computer {
    pub fn new() -> Self {
        Self {
            transpositions: RapidHashMap::default(),
        }
    }

    fn quiescence(
        &mut self,
        cb: &mut ColoredBoard,
        mut alpha: i32,
        beta: i32,
    ) -> i32 {
        let stand_pat = cb.board.eval(cb.color);
        if stand_pat >= beta {
            return beta;
        }
        if stand_pat > alpha {
            alpha = stand_pat;
        }

        let moves = cb.board.get_pseudolegal_moves(cb.color);

        cb.color = !cb.color;
        for m in moves {
            if !cb.board.occupied(m.to) {
                continue
            }

            let em = cb.board.do_move(m);
            let score = -self.quiescence(cb, -beta, -alpha);
            cb.board.undo_move(&em);

            if score >= beta {
                alpha = beta;
                break;
            }
            if score > alpha {
                alpha = score;
            }
        }
        cb.color = !cb.color;
        return alpha;
    }

    pub fn move_sort(board: &Board, a: &Move, b: &Move) -> std::cmp::Ordering {
        board
            .piece_at(b.to)
            .map_or(0, |p| p.points)
            .partial_cmp(&board.piece_at(a.to).map_or(0, |p| p.points))
            .unwrap()
    }

    fn query_cache(&self, cb: &ColoredBoard, depth: u8) -> Option<(i32, Option<Move>)> {
        self.transpositions
            .get(cb)
            .and_then(|&(d, best)| (d >= depth).then_some(best))
    }

    fn update_cache(
        &mut self,
        cb: &ColoredBoard,
        depth: u8,
        best: (i32, Option<Move>),
    ) {
        self.transpositions
            .entry(cb.clone())
            .and_modify(|e| {
                if depth > e.0 {
                    *e = (depth, best);
                }
            })
            .or_insert((depth, best));
    }

    fn negamax(
        &mut self,
        cb: &mut ColoredBoard,
        mut alpha: i32,
        beta: i32,
        depth: u8,
    ) -> (i32, Option<Move>) {
        let mut best = (-CHECKMATE, None);
        if let Some(best) = self.query_cache(&cb, depth) {
            return best;
        }

        let mut moves = cb.board.get_pseudolegal_moves(cb.color);
        moves.sort_by(|a, b| Self::move_sort(&cb.board, a, b));

        cb.color = !cb.color;
        for m in moves {
            let em = cb.board.do_move(m);

            let score = if depth > 0 {
                -self.negamax(cb, -beta, -alpha, depth - 1).0
            } else {
                -self.quiescence(cb, -beta, -alpha)
            };
            if score > best.0 {
                best = (score, Some(m));
            }

            cb.board.undo_move(&em);

            if best.0 > alpha {
                alpha = best.0;
                if alpha >= beta {
                    break;
                }
            }
        }
        cb.color = !cb.color;

        self.update_cache(&cb, depth, best);

        return best;
    }

    pub fn get_move(&mut self, board: &Board, color: Color, depth: u8) -> Option<(i32, Move)> {
        if board.piece_count <= 5 {
            return Some(endgame::probe_tablebase(board, color).expect("Communication error"));
        }

        // if let Some(opening_move) = opening::query_book(board) {
        //     return Some((CHECKMATE, opening_move));
        // }

        if let (eval, Some(m)) = self.negamax(
            &mut ColoredBoard {
                board: board.clone(),
                color,
            },
            -CHECKMATE,
            CHECKMATE,
            depth,
        ) {
            println!("cpu move cache size {}", self.transpositions.len());
            Some((eval, m))
        } else {
            None
        }
    }
}
