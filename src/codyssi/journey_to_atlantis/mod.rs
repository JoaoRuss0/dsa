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
        &P1::Problem1,
        &P2::Problem2,
        &P3::Problem3,
        &P4::Problem4,
        &P5::Problem5,
        &P6::Problem6,
        &P7::Problem7,
        &P8::Problem8,
        &P9::Problem9,
        &P10::Problem10,
        &P10::Problem10,
        &P11::Problem11,
        &P12::Problem12,
        &P13::Problem13,
        &P14::Problem14,
    ],
);
