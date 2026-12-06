mod P1;
mod P2;
mod P3;
mod P4;
mod P5;
mod P6;
mod P7;

use crate::flip_flop::puzzle::Puzzle;

pub const PUZZLE: Puzzle = Puzzle::new(&[
    P1::run,
    P2::run,
    P3::run,
    P4::run,
    P5::run,
    P6::run,
    P7::run,
]);
