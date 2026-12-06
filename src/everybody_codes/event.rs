use crate::everybody_codes::quest::Quest;

/// An Everybody Codes event. Its quests are private to its module, and these fields are private
/// here, so code elsewhere can only run all of it.
pub struct Event {
    name: &'static str,
    quests: &'static [&'static dyn Quest],
}

impl Event {
    pub const fn new(name: &'static str, quests: &'static [&'static dyn Quest]) -> Self {
        Event { name, quests }
    }

    pub fn execute(&self) {
        println!("{}", self.name);
        self.quests.iter().for_each(|quest| quest.run());
    }
}
