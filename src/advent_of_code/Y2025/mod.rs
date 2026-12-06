mod D1;
mod D10;
mod D11;
mod D2;
mod D3;
mod D4;
mod D5;
mod D6;
mod D7;
mod D8;
mod D9;

use crate::advent_of_code::year::Year;

pub const YEAR: Year = Year::new(
    2025,
    &[
        D1::run,
        D2::run,
        D3::run,
        D4::run,
        D5::run,
        D6::run,
        D7::run,
        D8::run,
        D9::run,
        D10::run,
        D11::run,
    ],
);
