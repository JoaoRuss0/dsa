use crate::codyssi::problem::Problem;

pub struct Challenge {
    name: &'static str,
    problems: &'static [&'static dyn Problem],
}

impl Challenge {
    pub const fn new(name: &'static str, problems: &'static [&'static dyn Problem]) -> Self {
        Challenge { name, problems }
    }

    pub fn execute(&self) {
        println!("  ├─ {}", self.name);
        self.problems.iter().for_each(|problem| problem.run());
    }
}
