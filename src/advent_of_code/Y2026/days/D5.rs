use crate::advent_of_code::day::Day;
use std::collections::HashSet;

const INPUT: &str = "input/advent_of_code/Y2026/D5.txt";

pub struct Day5;

impl Day for Day5 {
    fn run(&self) {
        println!("  │  ├─ Day 5 - Rhythmic Factory");

        let input = std::fs::read_to_string(INPUT).unwrap();
        println!("  │  │  ├─  Part 1: {}", combine_up_to_iterations(&input));
        println!(
            "  │  │  └─  Part 2: {}",
            combine_infinitely_conditionally(&input)
        );
    }
}

fn combine_up_to_iterations(input: &str) -> usize {
    combine(input, 3, |_| true)
}

fn combine_infinitely_conditionally(input: &str) -> usize {
    combine(input, usize::MAX, |n| n.checked_ilog10().unwrap_or(0) < 4)
}

fn combine(input: &str, iterations: usize, process_if: fn(&usize) -> bool) -> usize {
    let buttons = input
        .split_whitespace()
        .map(Button::try_from)
        .filter_map(Result::ok)
        .collect::<Vec<Button>>();

    let mut numbers = HashSet::from([0]);
    let mut frontier = numbers.clone();

    for _ in 0..iterations {
        let new = frontier
            .iter()
            .flat_map(|&n| buttons.iter().map(move |b| b.apply(n)))
            .filter(process_if)
            .collect::<HashSet<usize>>();

        frontier = new.difference(&numbers).copied().collect();
        numbers.extend(&frontier);

        if frontier.is_empty() {
            break;
        }
    }

    numbers.iter().sum()
}

#[derive(Copy, Clone)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Substitute(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, mut displayed: usize) -> usize {
        match self {
            Button::Append(a) => format!("{displayed}{a}").parse().unwrap(),
            Button::Multiply(m) => displayed * m,
            Button::Divide(d) => displayed / d,
            Button::Substitute(f, s) => {
                let mut new_displayed = 0;

                let mut i = 0;
                loop {
                    let mut rem = displayed % 10;
                    if rem == *f {
                        rem = *s;
                    }

                    displayed /= 10;
                    new_displayed += 10_usize.pow(i) * rem;
                    i += 1;

                    if displayed == 0 {
                        break;
                    }
                }

                new_displayed
            }
            Button::Octal => format!("{displayed:o}").parse().unwrap(),
            Button::Backspace => displayed / 10,
        }
    }
}

impl TryFrom<&str> for Button {
    type Error = String;

    fn try_from(token: &str) -> Result<Self, Self::Error> {
        let inner = token
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .ok_or(format!("not a button '{token}'"))?;

        match inner {
            "oct" => Ok(Button::Octal),
            "bksp" => Ok(Button::Backspace),
            s if s.starts_with('/') => Ok(Button::Divide(s[1..].parse().unwrap())),
            s if s.starts_with('*') => Ok(Button::Multiply(s[1..].parse().unwrap())),
            s if s.contains("->") => {
                let (from, to) = s.split_once("->").unwrap();
                Ok(Button::Substitute(
                    from.parse().unwrap(),
                    to.parse().unwrap(),
                ))
            }
            s => s
                .parse()
                .map(Button::Append)
                .map_err(|_| format!("unknown command '{s}'")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_of_example_results() {
        assert_eq!(
            4268,
            combine_up_to_iterations("[9] [*9] [/2] [1->9] [oct] [bksp]")
        );
    }

    #[test]
    fn sum_of_example_results_infinitely() {
        assert_eq!(
            35332647,
            combine_infinitely_conditionally("[9] [*9] [/2] [1->9] [oct] [bksp]")
        );
    }

    fn press(displayed: usize, button: &str) -> usize {
        Button::try_from(button).unwrap().apply(displayed)
    }

    #[test]
    fn append_button() {
        assert_eq!(3, press(0, "[3]"));
        assert_eq!(33, press(3, "[3]"));
    }

    #[test]
    fn multiply_button() {
        assert_eq!(0, press(0, "[*11]"));
        assert_eq!(1353, press(123, "[*11]"));
    }

    #[test]
    fn divide_button() {
        assert_eq!(16, press(118, "[/7]"));
        assert_eq!(2, press(16, "[/7]"));
    }

    #[test]
    fn substitute_button() {
        assert_eq!(808, press(101, "[1->8]"));
        assert_eq!(8, press(0, "[0->8]"));
    }

    #[test]
    fn octal_button() {
        assert_eq!(173, press(123, "[oct]"));
        assert_eq!(255, press(173, "[oct]"));
    }

    #[test]
    fn backspace_button() {
        assert_eq!(2, press(26, "[bksp]"));
        assert_eq!(0, press(2, "[bksp]"));
        assert_eq!(0, press(0, "[bksp]"));
    }

    fn my_input() -> String {
        std::fs::read_to_string(INPUT).unwrap()
    }

    #[test]
    fn part_1_with_my_input() {
        assert_eq!(22644, combine_up_to_iterations(&my_input()));
    }

    #[test]
    fn part_2_with_my_input() {
        assert_eq!(39659180, combine_infinitely_conditionally(&my_input()));
    }
}
