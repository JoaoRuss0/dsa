use crate::advent_of_code::day::Day;

pub struct Year {
    number: u16,
    days: &'static [&'static dyn Day],
}

impl Year {
    pub const fn new(number: u16, days: &'static [&'static dyn Day]) -> Self {
        Year { number, days }
    }

    pub fn execute(&self) {
        println!("  ├─ Year {}", self.number);
        self.days.iter().for_each(|day| day.run());
    }
}
