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
        &D1::Day1,
        &D2::Day2,
        &D3::Day3,
        &D4::Day4,
        &D5::Day5,
        &D6::Day6,
        &D7::Day7,
        &D8::Day8,
        &D9::Day9,
        &D10::Day10,
        &D11::Day11,
    ],
);
