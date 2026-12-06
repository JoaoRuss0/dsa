#![allow(non_snake_case)]
#![allow(dead_code)]

mod advent_of_code;
mod codyssi;
mod everybody_codes;
mod flip_flop;
mod leetcode;
mod problem;

use crate::advent_of_code::run::AdventOfCode;
use crate::codyssi::run::Codyssi;
use crate::everybody_codes::run::EverybodyCodes;
use crate::flip_flop::run::FlipFlop;
use crate::problem::Problem;

fn main() {
    let problems: Vec<Box<dyn Problem>> = vec![
        Box::new(AdventOfCode),
        Box::new(Codyssi),
        Box::new(EverybodyCodes),
        Box::new(FlipFlop),
    ];

    problems.iter().for_each(|problem| problem.execute());
}
