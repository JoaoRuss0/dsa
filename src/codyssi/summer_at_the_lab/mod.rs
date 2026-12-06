mod P1;
mod P2;
mod P3;
mod P4;

use crate::codyssi::challenge::Challenge;

pub const CHALLENGE: Challenge =
    Challenge::new("Summer at the Lab", &[P1::run, P2::run, P3::run, P4::run]);
