use crate::flip_flop::*;
use crate::website::Website;

pub struct FlipFlop;

impl Website for FlipFlop {
    fn execute(&self) {
        println!("Flip Flop");
        let years = [Y2025::year::YEAR];

        years.iter().for_each(|year| year.execute());
    }
}
