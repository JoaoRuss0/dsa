use crate::flip_flop::puzzle::Puzzle;

pub struct Year {
    number: u16,
    puzzles: &'static [&'static dyn Puzzle],
}

impl Year {
    pub const fn new(number: u16, puzzles: &'static [&'static dyn Puzzle]) -> Self {
        Year { number, puzzles }
    }

    pub fn execute(&self) {
        println!("  ├─ Year {}", self.number);
        self.puzzles.iter().for_each(|puzzle| puzzle.run());
    }
}
