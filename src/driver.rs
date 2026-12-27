use super::computer::Computer;
use super::game::*;
use std::sync::{Arc, Mutex, atomic::AtomicU32};

#[derive(Copy, Clone)]
pub struct ComputerResult {
    pub depth: u8,
    pub eval: i32,
    pub move_: Move,
}

pub struct ComputerDriver {
    enabled: bool,
    thread: Option<std::thread::JoinHandle<()>>,
    inner: Arc<ComputerDriverInner>,
}

struct ComputerDriverInner {
    best: Mutex<Option<(u32, ComputerResult)>>,
    time: AtomicU32,
    computer: Mutex<Computer>,
    board: Mutex<Option<Board>>,
}

impl ComputerDriver {
    pub fn new() -> Self {
        Self {
            enabled: true,
            thread: None,
            inner: Arc::new(ComputerDriverInner {
                time: AtomicU32::new(0),
                best: Mutex::new(None),
                computer: Mutex::new(Computer::new()),
                board: Mutex::new(None),
            }),
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.inner
            .time
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if !self.enabled {
            return;
        }
        self.analyze();
    }

    pub fn set_board(&mut self, board: Board) {
        *self.inner.board.lock().unwrap() = Some(board.clone());
        if !self.enabled {
            return;
        }
        self.analyze();
    }

    pub fn analyze(&mut self) {
        let inner = self.inner.clone();
        let Some(mut board) = inner.board.lock().unwrap().as_ref().cloned() else {
            return;
        };
        let now = 1 + inner.time.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        *inner.best.lock().unwrap() = None;
        self.thread = Some(std::thread::spawn(move || {
            for depth in 2..=4 {
                if let Some((eval, move_)) =
                    inner.computer.lock().unwrap().get_move(&mut board, depth)
                {
                    if inner.time.load(std::sync::atomic::Ordering::SeqCst) == now {
                        *inner.best.lock().unwrap() =
                            Some((now, ComputerResult { depth, eval, move_ }));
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
    pub history: Vec<ExecutedMove>,
    pub last_change: Option<(Square, Square)>,
    pub computer_driver: ComputerDriver,
}

impl BoardDriver {
    pub fn new() -> Self {
        let board = Board::new();
        let mut computer_driver = ComputerDriver::new();
        computer_driver.set_board(board.clone());

        Self {
            board,
            history: Vec::new(),
            last_change: None,
            computer_driver,
        }
    }

    pub fn process(&mut self, command: BoardDriverCommand) -> BoardDriverResponse {
        self.last_change = None;

        match command {
            BoardDriverCommand::Move(m) => {
                if !self.board.is_valid_move(m) {
                    return BoardDriverResponse::BadMove;
                }

                let em = self.board.do_move(m);
                self.last_change = Some((em.from, em.to));
                self.history.push(em);
            }

            BoardDriverCommand::Reset => *self = Self::new(),

            BoardDriverCommand::ComputerEnable(enable) => self.computer_driver.set_enabled(enable),

            BoardDriverCommand::Undo => {
                if let Some(em) = self.history.pop() {
                    self.board.undo_move(&em);
                    self.last_change = Some((em.to, em.from));
                }
            }
        }

        self.computer_driver.set_board(self.board.clone());

        if let Some(result) = self.board.is_game_over() {
            return BoardDriverResponse::GameOver(result);
        }

        debug_assert!(Board::from_fen(self.board.fen().as_str()).unwrap().zobrist_key == self.board.zobrist_key);

        BoardDriverResponse::Ok
    }
}
