use crate::advent_of_code::*;
use crate::website::Website;

pub struct AdventOfCode;

impl Website for AdventOfCode {
    fn execute(&self) {
        let years = [
            // Y2015::year::YEAR,
            // Y2016::year::YEAR,
            // Y2017::year::YEAR,
            // Y2018::year::YEAR,
            // Y2019::year::YEAR,
            // Y2020::year::YEAR,
            // Y2021::year::YEAR,
            // Y2022::year::YEAR,
            // Y2023::year::YEAR,
            // Y2024::year::YEAR,
            // Y2025::year::YEAR,
            Y2026::year::YEAR,
        ];

        println!("Advent of Code");
        years.iter().for_each(|year| year.execute());
    }
}
