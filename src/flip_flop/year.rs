use crate::flip_flop::puzzle::Puzzle;

/// A Flip Flop year. Its puzzles are private to its module, and these fields are private
/// here, so code elsewhere can only run all of it.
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
