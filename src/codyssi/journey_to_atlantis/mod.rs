mod P1;
mod P10;
mod P11;
mod P12;
mod P13;
mod P14;
mod P2;
mod P3;
mod P4;
mod P5;
mod P6;
mod P7;
mod P8;
mod P9;

use crate::codyssi::challenge::Challenge;

pub const CHALLENGE: Challenge = Challenge::new(
    "Journey to Atlantis",
    &[
        P1::run,
        P2::run,
        P3::run,
        P4::run,
        P5::run,
        P6::run,
        P7::run,
        P8::run,
        P9::run,
        P10::run,
        P10::run,
        P11::run,
        P12::run,
        P13::run,
        P14::run,
    ],
);
