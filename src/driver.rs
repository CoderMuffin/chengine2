use super::game::*;
use std::sync::{Arc, Mutex, atomic::AtomicU32};
use super::computer::Computer;

#[derive(Copy, Clone)]
pub struct ComputerResult {
    pub depth: u8,
    pub eval: i32,
    pub move_: Move,
}

pub struct ComputerDriver {
    enabled: bool,
    thread: Option<std::thread::JoinHandle<()>>,
    inner: Arc<ComputerDriverInner>
}

struct ComputerDriverInner {
    best: Mutex<Option<(u32, ComputerResult)>>,
    time: AtomicU32,
    computer: Mutex<Computer>
}

impl ComputerDriver {
    pub fn new() -> Self {
        Self {
            enabled: true,
            thread: None,
            inner: Arc::new(ComputerDriverInner {
                time: AtomicU32::new(0),
                best: Mutex::new(None),
                computer: Mutex::new(Computer::new())
            })
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.inner.time.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn set_board(&mut self, board: &Board, color: Color) {
        if !self.enabled {
            return;
        }

        let board = board.clone();
        let inner = self.inner.clone();
        let now = 1 + self.inner.time.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        *inner.best.lock().unwrap() = None;
        self.thread = Some(std::thread::spawn(move || {
            for depth in 2..=4 {
                if let Some((eval, move_)) = inner.computer.lock().unwrap().get_move(&board, color, depth) {
                    if inner.time.load(std::sync::atomic::Ordering::SeqCst) == now {
                        *inner.best.lock().unwrap() = Some((now, ComputerResult { depth, eval, move_ }));
                    } else {
                        break;
                    }
                } else {
                    println!("computer failure!");
                    break;
                }
            }
        }))
    }

    pub fn best(&mut self) -> Option<ComputerResult> {
        self.inner.best.lock().unwrap().and_then(|(time, result)| {
            if time == self.inner.time.load(std::sync::atomic::Ordering::SeqCst) {
                Some(result)
            } else {
                None
            }
        })
    }
}

pub enum BoardDriverCommand {
    Move(Move),
    ComputerEnable(bool),
    Undo,
    Reset,
}

pub enum BoardDriverResponse {
    Ok,
    BadMove,
    GameOver(GameResult),
}

pub struct BoardDriver {
    pub board: Board,
    pub color: Color,
    pub history: Vec<ExecutedMove>,
    pub last_change: Option<(Square, Square)>,
    pub computer_driver: ComputerDriver,
}

impl BoardDriver {
    pub fn new() -> Self {
        let board = Board::new();
        let mut computer_driver = ComputerDriver::new();
        computer_driver.set_board(&board, Color::White);

        Self {
            board,
            color: Color::White,
            history: Vec::new(),
            last_change: None,
            computer_driver,
        }
    }

    pub fn process(&mut self, command: BoardDriverCommand) -> BoardDriverResponse {
        self.last_change = None;

        match command {
            BoardDriverCommand::Move(m) => {
                let valid_move = self.board.piece_at(m.from).is_some_and(|p| {
                    let mut moves = Vec::new();
                    p.get_pseudolegal_moves(&self.board, m.from, &mut moves);
                    self.board.filter_checks(&mut moves, self.color);
                    println!("{moves:?}");
                    moves.iter().any(|piece_move| piece_move.to == m.to)
                });

                if !self.board.is_color(m.from, self.color) || !valid_move {
                    return BoardDriverResponse::BadMove;
                }

                let em = self.board.do_move(m);
                self.last_change = Some((em.from, em.to));
                self.color = !self.color;
                self.history.push(em);
            }

            BoardDriverCommand::Reset => *self = Self::new(),

            BoardDriverCommand::ComputerEnable(enable) => self.computer_driver.set_enabled(enable),

            BoardDriverCommand::Undo => {
                if let Some(em) = self.history.pop() {
                    self.board.undo_move(&em);
                    self.last_change = Some((em.to, em.from));
                    self.color = !self.color;
                }
            }
        }

        self.computer_driver.set_board(&self.board, self.color);

        if let Some(result) = self.board.is_game_over(self.color) {
            return BoardDriverResponse::GameOver(result);
        }

        BoardDriverResponse::Ok
    }
}
