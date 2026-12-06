use crate::problem::Problem;

pub struct Event {
    name: &'static str,
    problems: &'static [Problem],
}

impl Event {
    pub const fn new(name: &'static str, problems: &'static [Problem]) -> Self {
        Event { name, problems }
    }

    pub fn execute(&self) {
        println!("{}", self.name);
        self.problems.iter().for_each(|problem| problem());
    }
}
