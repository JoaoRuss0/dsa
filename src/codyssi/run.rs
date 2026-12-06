use crate::codyssi::*;
use crate::problem::Problem;

pub struct Codyssi;

impl Problem for Codyssi {
    fn execute(&self) {
        println!("Summer at the Lab");
        summer_at_the_lab::P1::run();
        summer_at_the_lab::P2::run();
        summer_at_the_lab::P3::run();
        summer_at_the_lab::P4::run();

        println!("\nJourney to Atlantis");
        journey_to_atlantis::P1::run();
        journey_to_atlantis::P2::run();
        journey_to_atlantis::P3::run();
        journey_to_atlantis::P4::run();
        journey_to_atlantis::P5::run();
        journey_to_atlantis::P6::run();
        journey_to_atlantis::P7::run();
        journey_to_atlantis::P8::run();
        journey_to_atlantis::P9::run();
        journey_to_atlantis::P10::run();
        journey_to_atlantis::P10::run();
        journey_to_atlantis::P11::run();
        journey_to_atlantis::P12::run();
        journey_to_atlantis::P13::run();
        journey_to_atlantis::P14::run();
    }
}
