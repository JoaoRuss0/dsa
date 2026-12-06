mod D1;
mod D2;

use crate::advent_of_code::year::Year;

pub const YEAR: Year = Year::new(2016, &[D1::run, D2::run]);
