use crate::advent_of_code::day::Day;
use std::cmp::min;
use std::collections::HashMap;

pub struct Day6;

impl Day for Day6 {
    fn run(&self) {
        println!("  │  ├─ Day 6 - Tuning Trouble");

        let path = "input/advent_of_code/Y2022/D6.txt";
        let input = std::fs::read_to_string(path)
            .unwrap()
            .chars()
            .collect::<Vec<char>>();

        println!("  │  │  ├─  Part 1: {:?}", find_marker(&input, 4));
        println!("  │  │  └─  Part 2: {:?}", find_marker(&input, 14));
    }
}

fn find_marker(input: &[char], sequence_size: usize) -> Option<usize> {
    let mut seen = HashMap::new();

    for i in 0..input.len() {
        let c = input[i];
        match seen.contains_key(&c) {
            false => seen.insert(c, i),
            true => {
                let to_remove_count = min(sequence_size - 1, seen[&c]);
                (i - to_remove_count..=seen[&c]).for_each(|j| {
                    seen.remove(&input[j]);
                });
                seen.insert(c, i);
                continue;
            }
        };

        if seen.len() == sequence_size {
            return Some(i + 1);
        }
    }
    None
}
