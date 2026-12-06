use crate::advent_of_code::day::Day;

/// An Advent of Code year. Its days are private to its module, and these fields are private
/// here, so code elsewhere can only run all of it.
pub struct Year {
    number: u16,
    days: &'static [&'static dyn Day],
}

impl Year {
    pub const fn new(number: u16, days: &'static [&'static dyn Day]) -> Self {
        Year { number, days }
    }

    pub fn execute(&self) {
        println!("Year {}", self.number);
        self.days.iter().for_each(|day| day.run());
    }
}
