pub mod console;
pub mod window;

use super::game::*;

pub struct BoardDisplayInfo {
    pub turn: Color,
    pub last_move: Option<Move>,
}

pub enum BoardDriverCommand {
    Move(Move),
    Undo,
    Quit,
}

pub trait BoardDisplay {
    fn get_command(&mut self, board: &Board, color: Color) -> BoardDriverCommand;
    fn set_board(&mut self, board: &Board, info: BoardDisplayInfo);
    fn send_feedback(&mut self, feedback: &str);
}

pub struct BoardDriver<'a> {
    pub board: Board,
    pub color: Color,
    pub display: &'a mut dyn BoardDisplay,
    pub history: Vec<ExecutedMove>
}

impl<'a> BoardDriver<'a> {
    pub fn new(display: &'a mut dyn BoardDisplay) -> Self {
        Self {
            board: Board::new(),
            color: Color::White,
            history: Vec::new(),
            display,
        }
    }

    pub fn play(&mut self) {
        let mut highlight_move = None;

        loop {
            self.display.set_board(
                &self.board,
                BoardDisplayInfo {
                    turn: self.color,
                    last_move: highlight_move,
                },
            );

            if self.board.is_in_checkmate(self.color) {
                self.display.send_feedback("Checkmate!");
                break;
            }

            highlight_move = None;

            match self.display.get_command(&self.board, self.color) {
                BoardDriverCommand::Move(m) => {
                    let valid_move = self.board.piece_at(m.from).is_some_and(|p| {
                        let mut moves = Vec::new();
                        p.get_moves(&self.board, m.from, &mut moves);
                        self.board.filter_checks(&mut moves, self.color);
                        println!("{moves:?}");
                        moves.iter().any(|piece_move| piece_move.to == m.to)
                    });

                    if valid_move {
                        let em = self.board.do_move(m);
                        highlight_move = Some(Move::new(em.from, em.to));
                        self.color = !self.color;
                        self.history.push(em);
                    } else {
                        self.display.send_feedback("Invalid move");
                    }
                },

                BoardDriverCommand::Undo => {
                    if let Some(em) = self.history.pop() {
                        self.board.undo_move(&em);
                        highlight_move = Some(Move::new(em.to, em.from));
                        self.color = !self.color;
                    } else {
                        self.display.send_feedback("No more moves to undo");
                    }
                },

                BoardDriverCommand::Quit => break
            }
        }
    }
}
