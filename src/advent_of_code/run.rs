use crate::advent_of_code::*;
use crate::website::Website;

pub struct AdventOfCode;

impl Website for AdventOfCode {
    fn execute(&self) {
        let years = [
            // Y2015::YEAR,
            // Y2016::YEAR,
            // Y2017::YEAR,
            // Y2018::YEAR,
            // Y2019::YEAR,
            // Y2020::YEAR,
            // Y2021::YEAR,
            // Y2022::YEAR,
            // Y2023::YEAR,
            // Y2024::YEAR,
            // Y2025::YEAR,
            Y2026::YEAR,
        ];

        years.iter().for_each(|year| year.execute());
    }
}
