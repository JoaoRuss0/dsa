use crate::flip_flop::*;
use crate::website::Website;

pub struct FlipFlop;

impl Website for FlipFlop {
    fn execute(&self) {
        let years = [Y2025::year::YEAR];

        println!("Flip Flop");
        years.iter().for_each(|year| year.execute());
    }
}
