mod D1;
mod D2;
mod D3;
mod D4;
mod D5;
mod D6;

use crate::advent_of_code::year::Year;

pub const YEAR: Year = Year::new(
    2024,
    &[D1::run, D2::run, D3::run, D4::run, D5::run, D6::run],
);
