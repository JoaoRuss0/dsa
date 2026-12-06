mod D1;
mod D2;
mod D3;
mod D4;
mod D5;
mod D6;

use crate::advent_of_code::year::Year;

pub const YEAR: Year = Year::new(
    2024,
    &[
        &D1::Day1,
        &D2::Day2,
        &D3::Day3,
        &D4::Day4,
        &D5::Day5,
        &D6::Day6,
    ],
);
