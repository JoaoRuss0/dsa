mod P1;
mod P2;
mod P3;
mod P4;
mod P5;
mod P6;
mod P7;

use crate::flip_flop::year::Year;

pub const YEAR: Year = Year::new(&[
    &P1::Puzzle1,
    &P2::Puzzle2,
    &P3::Puzzle3,
    &P4::Puzzle4,
    &P5::Puzzle5,
    &P6::Puzzle6,
    &P7::Puzzle7,
]);
