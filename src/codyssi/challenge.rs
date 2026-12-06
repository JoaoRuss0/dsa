use crate::codyssi::problem::Problem;

/// A Codyssi challenge. Its problems are private to its module, and these fields are private
/// here, so code elsewhere can only run all of it.
pub struct Challenge {
    name: &'static str,
    problems: &'static [&'static dyn Problem],
}

impl Challenge {
    pub const fn new(name: &'static str, problems: &'static [&'static dyn Problem]) -> Self {
        Challenge { name, problems }
    }

    pub fn execute(&self) {
        println!("{}", self.name);
        self.problems.iter().for_each(|problem| problem.run());
    }
}
