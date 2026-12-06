use crate::advent_of_code::day::Day;
use crate::advent_of_code::Y2026::days::D2::Pattern::{Blue, Green, Orange, Red, Violet, Yellow};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::convert::TryFrom;

pub struct Day2;

impl Day for Day2 {
    fn run(&self) {
        println!("  │  ├─ Day 2 - Fulminating Farmland");

        let path = "input/advent_of_code/Y2026/D2.txt";
        let input = std::fs::read_to_string(path).unwrap();

        let mut counts = HashMap::new();

        let mut i: u64 = 0;
        for c in input
            .trim()
            .chars()
            .map(Pattern::try_from)
            .filter_map(Result::ok)
        {
            let len = Pattern::SEQUENCE.len() as u64;
            let curr = i % len;
            let next = c.position() as u64;
            i += match next.cmp(&curr) {
                Ordering::Less => next + len - curr,
                Ordering::Equal => len,
                Ordering::Greater => next - curr,
            };

            *counts.entry(c).or_insert(0) += 1;
        }

        println!("  │  │  ├─  Part 1: {}", i);

        let mut reordered = counts[&Red] * 6;
        let mut possible = counts.keys().cloned().collect::<HashSet<_>>();
        possible.remove(&Red);
        let mut last = Red;

        while let Some(curr) = last.furthest(&possible) {
            reordered += (Pattern::SEQUENCE.len() - last.position() + curr.position())
                % Pattern::SEQUENCE.len();
            reordered += (counts[&curr] - 1) * 6;
            possible.remove(&curr);
            last = curr.clone();
        }

        println!("  │  │  └─  Part 2: {}", reordered);
    }
}

#[derive(Ord, PartialOrd, Eq, PartialEq, Hash, Clone, Copy)]
enum Pattern {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Pattern {
    const SEQUENCE: [Pattern; 6] = [Red, Orange, Yellow, Green, Blue, Violet];

    fn position(self) -> usize {
        self as usize
    }

    fn furthest(self, possible: &HashSet<Self>) -> Option<Pattern> {
        if possible.is_empty() {
            return None;
        }

        let pos = self.position();
        for i in 0..Self::SEQUENCE.len() {
            let candidate = &Self::SEQUENCE
                [(pos as i32 - i as i32).rem_euclid(Self::SEQUENCE.len() as i32) as usize];
            if possible.contains(candidate) {
                return Some(*candidate);
            }
        }
        None
    }
}

impl TryFrom<char> for Pattern {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Red),
            'o' => Ok(Orange),
            'y' => Ok(Yellow),
            'g' => Ok(Green),
            'b' => Ok(Blue),
            'v' => Ok(Violet),
            other => Err(other),
        }
    }
}
