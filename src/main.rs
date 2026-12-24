use dsa::advent_of_code::site::AdventOfCode;
use dsa::codyssi::site::Codyssi;
use dsa::everybody_codes::site::EverybodyCodes;
use dsa::flip_flop::site::FlipFlop;
use dsa::website::Website;

fn main() {
    let websites: Vec<Box<dyn Website>> = vec![
        Box::new(AdventOfCode),
        //Box::new(Codyssi),
        //Box::new(EverybodyCodes),
        //Box::new(FlipFlop),
    ];

    websites.iter().for_each(|website| website.execute());
}
