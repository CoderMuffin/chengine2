use std::io::Write;

use crate::game::*;
use crate::driver::*;

fn truecolor(r: u8, g: u8, b: u8, bg: bool) -> String {
    return format!("\x1b[1;{}8;2;{r};{g};{b}m", if bg { 4 } else { 3 });
}

pub struct ConsoleBoardDisplay {
    stdin: std::io::Stdin,
    driver: BoardDriver,
}

impl ConsoleBoardDisplay {
    pub fn new() -> Self {
        Self {
            stdin: std::io::stdin(),
            driver: BoardDriver::new(),
        }
    }

    fn draw(&mut self) {
        let sq_a = truecolor(120, 120, 120, true);
        let sq_b = truecolor(140, 140, 140, true);
        let piece_w = truecolor(255, 255, 255, false);
        let piece_b = truecolor(0, 0, 0, false);

        let mut forward_y: Vec<u8> = (0..8).collect();
        let mut forward_x: Vec<u8> = (0..8).collect();
        match self.driver.color {
            Color::White => forward_y.reverse(),
            Color::Black => forward_x.reverse(),
        }

        for y in forward_y {
            for &x in &forward_x {
                let square = (x, y).into();

                let highlight_color = if self
                    .driver
                    .last_change
                    .is_some_and(|m| m.0 == square || m.1 == square)
                {
                    "\x1b[1;48;5;11;38;5;0m"
                } else {
                    match (x + y) % 2 {
                        0 => &sq_a,
                        _ => &sq_b,
                    }
                };

                if let Some(piece) = self.driver.board.piece_at(square) {
                    print!(
                        "{} {}{} \x1b[0m",
                        highlight_color,
                        match piece.color {
                            Color::White => &piece_w,
                            Color::Black => &piece_b,
                        },
                        match piece.color {
                            Color::White => piece.id.to_ascii_uppercase(),
                            Color::Black => piece.id,
                        }
                    );
                } else {
                    print!("{}   \x1b[0m", highlight_color);
                }
            }
            print!(" {}\n", y + 1);
        }
        print!(
            " {}\n",
            match self.driver.color {
                Color::White => "a  b  c  d  e  f  g  h",
                Color::Black => "h  g  f  e  d  c  b  a",
            }
        );
        println!();
    }

    fn play(&mut self) {
        let mut input = String::new();

        loop {
            input.clear();
            print!("> ");
            let _ = std::io::stdout().flush();

            self.stdin.read_line(&mut input).unwrap();

            input = input.trim().to_lowercase();
            let response = if input == "undo" {
                self.driver.process(BoardDriverCommand::Undo)
            } else if input == "quit" {
                break;
            } else if input == "cpu" {
                if let Some(ComputerResult { depth, eval, move_ }) =
                    self.driver.computer_driver.best()
                {
                    println!("depth: {depth}, eval: {eval}");
                    self.driver.process(BoardDriverCommand::Move(move_))
                } else {
                    continue;
                }
            } else if let Some(m) = Move::from_uci(&input) {
                self.driver.process(BoardDriverCommand::Move(m))
            } else {
                println!("?");
                continue;
            };

            match response {
                BoardDriverResponse::Ok => self.draw(),
                BoardDriverResponse::BadMove => println!("bad move"),
                BoardDriverResponse::GameOver(_result) => {
                    println!("game over");
                    break;
                }
            }
        }
    }
}
