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
        &Q1::Quest1,
        &Q2::Quest2,
        &Q3::Quest3,
        &Q4::Quest4,
        &Q5::Quest5,
        &Q6::Quest6,
        &Q7::Quest7,
    ],
);
