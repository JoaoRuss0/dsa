use crate::codyssi::*;
use crate::website::Website;

pub struct Codyssi;

impl Website for Codyssi {
    fn execute(&self) {
        let challenges = [
            summer_at_the_lab::challenge::CHALLENGE,
            journey_to_atlantis::challenge::CHALLENGE,
        ];

        for (i, challenge) in challenges.iter().enumerate() {
            if i > 0 {
                println!();
            }
            challenge.execute();
        }
    }
}
