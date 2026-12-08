use crate::advent_of_code::day::Day;
use std::collections::{BTreeSet, HashMap};

const INPUT: &str = "input/advent_of_code/Y2026/D1.txt";

pub struct Day1;

impl Day for Day1 {
    fn run(&self) {
        println!("  │  ├─ Day 1 - Dusty Shed");

        let input = std::fs::read_to_string(INPUT).unwrap();

        let products = id_products(&input);

        println!("  │  │  ├─  Part 1: {}", products.most_common);
        println!("  │  │  └─  Part 2: {}", products.least_common);
    }
}

fn id_products(input: &str) -> Products {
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

    Products {
        most_common: ordered.iter().rev().take(3).map(|v| v.value).product(),
        least_common: ordered.iter().take(3).map(|v| v.value).product(),
    }
}

struct Products {
    most_common: i32,
    least_common: i32,
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct ValueCount {
    count: usize,
    value: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Products {
        let ids = "
            57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
        ";
        let lines: Vec<&str> = ids.split_whitespace().collect();
        id_products(&lines.join("\n"))
    }

    #[test]
    fn product_of_the_three_most_common_ids() {
        assert_eq!(186276, example().most_common);
    }

    #[test]
    fn product_of_the_three_least_common_ids() {
        assert_eq!(193050, example().least_common);
    }

    fn my_input() -> Products {
        let input = std::fs::read_to_string(INPUT).unwrap();
        id_products(&input)
    }

    #[test]
    fn part_1_with_my_input() {
        assert_eq!(369234600, my_input().most_common);
    }

    #[test]
    fn part_2_with_my_input() {
        assert_eq!(449414595, my_input().least_common);
    }
}
