use crate::flip_flop::*;
use crate::website::Website;

pub struct FlipFlop;

impl Website for FlipFlop {
    fn execute(&self) {
        println!("Flip Flop");
        let puzzles = [Y2025::PUZZLE];

        puzzles.iter().for_each(|puzzle| puzzle.execute());
    }
}
