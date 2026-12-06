use crate::flip_flop::puzzle::Puzzle;

pub struct Year {
    puzzles: &'static [&'static dyn Puzzle],
}

impl Year {
    pub const fn new(puzzles: &'static [&'static dyn Puzzle]) -> Self {
        Year { puzzles }
    }

    pub fn execute(&self) {
        self.puzzles.iter().for_each(|puzzle| puzzle.run());
    }
}
