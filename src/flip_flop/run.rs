use crate::problem::Problem;

pub struct FlipFlop;

impl Problem for FlipFlop {
    fn execute(&self) {
        println!("Flip Flop");
        crate::flip_flop::Y2025::P1::run();
        crate::flip_flop::Y2025::P2::run();
        crate::flip_flop::Y2025::P3::run();
        crate::flip_flop::Y2025::P4::run();
        crate::flip_flop::Y2025::P5::run();
        crate::flip_flop::Y2025::P6::run();
        crate::flip_flop::Y2025::P7::run();
    }
}
