use crate::everybody_codes::echoes_of_enigmatus;
use crate::problem::Problem;

pub struct EverybodyCodes;

impl Problem for EverybodyCodes {
    fn execute(&self) {
        //println!("Kingdom of Algorithmia");
        //kingdom_of_algorithmia::Q1::run();
        //kingdom_of_algorithmia::Q2::run();
        //kingdom_of_algorithmia::Q3::run();
        //kingdom_of_algorithmia::Q4::run();
        //kingdom_of_algorithmia::Q5::run();
        //kingdom_of_algorithmia::Q6::run();
        //kingdom_of_algorithmia::Q7::run();

        println!("Echoes of Enigmatus");
        echoes_of_enigmatus::Q1::run();
        echoes_of_enigmatus::Q2::run();
    }
}
