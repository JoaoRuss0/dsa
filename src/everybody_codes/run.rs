use crate::everybody_codes::*;
use crate::website::Website;

pub struct EverybodyCodes;

impl Website for EverybodyCodes {
    fn execute(&self) {
        let events = [
            // kingdom_of_algorithmia::EVENT,
            echoes_of_enigmatus::EVENT,
        ];

        events.iter().for_each(|event| event.execute());
    }
}
