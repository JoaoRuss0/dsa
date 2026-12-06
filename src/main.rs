#![allow(non_snake_case)]
#![allow(dead_code)]

mod advent_of_code;
mod codyssi;
mod everybody_codes;
mod flip_flop;
mod leetcode;
mod problem;
mod website;

use crate::advent_of_code::run::AdventOfCode;
use crate::codyssi::run::Codyssi;
use crate::everybody_codes::run::EverybodyCodes;
use crate::flip_flop::run::FlipFlop;
use crate::website::Website;

fn main() {
    let websites: Vec<Box<dyn Website>> = vec![
        Box::new(AdventOfCode),
        Box::new(Codyssi),
        Box::new(EverybodyCodes),
        Box::new(FlipFlop),
    ];

    websites.iter().for_each(|website| website.execute());
}
