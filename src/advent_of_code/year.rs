use crate::problem::Problem;

/// An Advent of Code year. Its problems are private to its module, and these fields are private
/// here, so code elsewhere can only run all of it.
pub struct Year {
    number: u16,
    problems: &'static [Problem],
}

impl Year {
    pub const fn new(number: u16, problems: &'static [Problem]) -> Self {
        Year { number, problems }
    }

    pub fn execute(&self) {
        println!("Year {}", self.number);
        self.problems.iter().for_each(|problem| problem());
    }
}
