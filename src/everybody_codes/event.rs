use crate::everybody_codes::quest::Quest;

pub struct Event {
    name: &'static str,
    quests: &'static [&'static dyn Quest],
}

impl Event {
    pub const fn new(name: &'static str, quests: &'static [&'static dyn Quest]) -> Self {
        Event { name, quests }
    }

    pub fn execute(&self) {
        println!("  ├─ {}", self.name);
        self.quests.iter().for_each(|quest| quest.run());
    }
}
