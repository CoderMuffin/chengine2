use super::super::game::*;

use lazy_static::lazy_static;
use serde::Deserialize;
use serde_json;

#[derive(Deserialize, Debug)]
struct EndgameResponse {
    mainline: Vec<EndgameMove>,
    winner: Option<String>
}
#[derive(Deserialize, Debug)]
struct EndgameMove {
    uci: String,
}

lazy_static! {
    static ref MEMORY: dashmap::DashMap<String, Move> = dashmap::DashMap::new();
}

// https://github.com/lichess-org/lila-tablebase
pub fn probe_tablebase(board: &Board, color: Color) -> Result<(i32, Move), &str> {
    let req = "http://tablebase.lichess.ovh/standard/mainline?fen=".to_string() + &board.fen(color);
    println!("{:?}", req);

    let res_text = match reqwest::blocking::get(req) {
        Ok(r) => match r.text() {
            Ok(r2) => r2,
            Err(..) => return Err("Couldn't get text from response"),
        },
        Err(..) => return Err("GET request failed"),
    };
    match serde_json::from_str::<EndgameResponse>(&res_text) {
        Ok(endgame_res) => {
            let eval = color.sign(match endgame_res.winner.as_deref() {
                Some("w") => CHECKMATE,
                Some("b") => -CHECKMATE,
                None => 0,
                _ => return Err("Unexpected winner value"),
            });
            Ok((eval, Move::from_uci(&endgame_res.mainline[0].uci).unwrap()))
        },
        Err(..) => {
            println!("JSON parse error: response '{}'", res_text);
            Err("JSON parse error")
        }
    }
}
