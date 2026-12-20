use criterion::{Criterion, criterion_group, criterion_main};

use chengine2::{computer::*, game::*};
use std::hint::black_box;

fn time_to_move(c: &mut Criterion) {
    let boards: Vec<Board> = include_str!("../fens.txt")
        .lines()
        .map(|fen| Board::from_fen(fen).unwrap())
        .collect();

    for (i, board) in boards.iter().take(5).enumerate() {
        c.bench_function(format!("computer depth 4 board {i}").as_str(), |b| {
            b.iter(|| Computer::new().get_move(black_box(board), Color::White, 4))
        });
    }
}

criterion_group!(benches, time_to_move);
criterion_main!(benches);
