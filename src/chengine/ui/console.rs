use std::io::Write;
use crate::chengine::computer::Computer;

use super::*;

fn truecolor(r: u8, g: u8, b: u8, bg:bool) -> String {
    return format!("\x1b[1;{}8;2;{r};{g};{b}m", if bg { 4 } else { 3 });
}

pub struct ConsoleBoardDisplay {
    stdin: std::io::Stdin
}

impl ConsoleBoardDisplay {
    pub fn new() -> Self {
        Self {
            stdin: std::io::stdin(),
        }
    }
}

impl BoardDisplay for ConsoleBoardDisplay {
    fn set_board(&mut self, board: &Board, options: BoardDisplayInfo) {
        let sq_a = truecolor(120, 120, 120, true);
        let sq_b = truecolor(140, 140, 140, true);
        let piece_w = truecolor(255, 255, 255, false);
        let piece_b = truecolor(0, 0, 0, false);

        let mut forward_y: Vec<u8> = (0..8).collect();
        let mut forward_x: Vec<u8> = (0..8).collect();
        match options.turn {
            Color::White => forward_y.reverse(),
            Color::Black => forward_x.reverse(),
        }

        for y in forward_y {
            for &x in &forward_x {
                let square = (x, y).into();

                let highlight_color = if options.last_move.is_some_and(|m| m.from == square || m.to == square) {
                    "\x1b[1;48;5;11;38;5;0m"
                } else {
                    match (x + y) % 2 {
                        0 => &sq_a,
                        _ => &sq_b
                    }
                };

                if let Some(piece) = board.piece_at(square) {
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
            match options.turn {
                Color::White => "a  b  c  d  e  f  g  h",
                Color::Black => "h  g  f  e  d  c  b  a",
            }
        );
        println!();
    }

    fn get_command(&mut self, board: &Board, color: Color) -> BoardDriverCommand {
        let mut input = String::new();

        loop {
            input.clear();
            print!("> ");
            let _ = std::io::stdout().flush();
            
            self.stdin.read_line(&mut input).unwrap();

            input = input.trim().to_lowercase();
            if input == "undo" {
                return BoardDriverCommand::Undo;
            } else if input == "quit" {
                return BoardDriverCommand::Quit;
            } else if input == "cpu" {
                if let Some((e, m)) = Computer::get_move(board, color, 6) {
                    println!("score: {}", e);
                    return BoardDriverCommand::Move(m);
                } else {
                    println!("Computer stuck");
                }
            } else if let Some(m) = Move::from_uci(&input) {
                return BoardDriverCommand::Move(m);
            }

            println!("?");
        }
    }

    fn send_feedback(&mut self, feedback: &str) {
        println!("{}", feedback);
    }
}
