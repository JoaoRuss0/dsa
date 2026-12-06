mod Q1;
mod Q2;
mod Q3;
mod Q4;
mod Q5;
mod Q6;
mod Q7;

use crate::everybody_codes::event::Event;

pub const EVENT: Event = Event::new(
    "Kingdom of Algorithmia",
    &[
        Q1::run,
        Q2::run,
        Q3::run,
        Q4::run,
        Q5::run,
        Q6::run,
        Q7::run,
    ],
);
