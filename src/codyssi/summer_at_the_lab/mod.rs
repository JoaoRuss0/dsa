mod P1;
mod P2;
mod P3;
mod P4;

use crate::codyssi::challenge::Challenge;

pub const CHALLENGE: Challenge = Challenge::new(
    "Summer at the Lab",
    &[&P1::Problem1, &P2::Problem2, &P3::Problem3, &P4::Problem4],
);
