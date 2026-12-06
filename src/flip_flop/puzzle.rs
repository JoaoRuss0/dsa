use crate::problem::Problem;

/// A Flip Flop puzzle. Its problems are private to its module, and these fields are private
/// here, so code elsewhere can only run all of it.
pub struct Puzzle {
    problems: &'static [Problem],
}

impl Puzzle {
    pub const fn new(problems: &'static [Problem]) -> Self {
        Puzzle { problems }
    }

    pub fn execute(&self) {
        self.problems.iter().for_each(|problem| problem());
    }
}
