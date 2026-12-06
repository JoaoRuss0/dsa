use crate::advent_of_code::day::Day;
use std::collections::{BTreeSet, HashMap};

pub struct Day1;

impl Day for Day1 {
    fn run(&self) {
        println!("  │  ├─ Day 1 - Dusty Shed");

        let path = "input/advent_of_code/Y2026/D1.txt";
        let input = std::fs::read_to_string(path).unwrap();

        let mut counts = HashMap::new();
        for line in input.lines() {
            if let Ok(v) = line.parse::<i32>() {
                *counts.entry(v).or_insert(0) += 1;
            }
        }

        let ordered: BTreeSet<ValueCount> = counts
            .into_iter()
            .map(|(value, count)| ValueCount { count, value })
            .collect();

        println!(
            "  │  │  ├─  Part 1: {}",
            ordered
                .iter()
                .rev()
                .take(3)
                .map(|v| v.value)
                .product::<i32>()
        );
        println!(
            "  │  │  └─  Part 2: {}",
            ordered.iter().take(3).map(|v| v.value).product::<i32>()
        );
    }
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct ValueCount {
    count: usize,
    value: i32,
}
