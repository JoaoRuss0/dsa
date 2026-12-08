use crate::advent_of_code::Y2026::days::D2::Pattern::{Blue, Green, Orange, Red, Violet, Yellow};
use crate::advent_of_code::day::Day;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::convert::TryFrom;

const INPUT: &str = "input/advent_of_code/Y2026/D2.txt";

pub struct Day2;

impl Day for Day2 {
    fn run(&self) {
        println!("  │  ├─ Day 2 - Fulminating Farmland");

        let input = std::fs::read_to_string(INPUT).unwrap();

        let distances = travel(&input);

        println!("  │  │  ├─  Part 1: {}", distances.original);
        println!("  │  │  └─  Part 2: {}", distances.rearranged);
    }
}

fn travel(program: &str) -> Distances {
    let mut counts = HashMap::new();

    let mut i: u64 = 0;
    for c in program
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

    let mut reordered = counts.get(&Red).copied().unwrap_or(0) * 6;
    let mut possible = counts.keys().cloned().collect::<HashSet<_>>();
    possible.remove(&Red);
    let mut last = Red;

    while let Some(curr) = last.furthest(&possible) {
        reordered +=
            (Pattern::SEQUENCE.len() - last.position() + curr.position()) % Pattern::SEQUENCE.len();
        reordered += (counts[&curr] - 1) * 6;
        possible.remove(&curr);
        last = curr;
    }

    Distances {
        original: i,
        rearranged: reordered,
    }
}

struct Distances {
    original: u64,
    rearranged: usize,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_obbvb() {
        assert_eq!(16, travel("obbvb").original);
    }

    #[test]
    fn distance_roygbv() {
        assert_eq!(11, travel("roygbv").original);
    }

    #[test]
    fn distance_vbgyor() {
        assert_eq!(30, travel("vbgyor").original);
    }

    #[test]
    fn distance_vvvvvv() {
        assert_eq!(35, travel("vvvvvv").original);
    }

    #[test]
    fn rearranged_distance_rybryb() {
        assert_eq!(32, travel("rybryb").rearranged);
    }

    #[test]
    fn rearranged_distance_vrvbvg() {
        assert_eq!(33, travel("vrvbvg").rearranged);
    }

    #[test]
    fn rearranged_distance_groovyyoyo() {
        assert_eq!(55, travel("groovyyoyo").rearranged);
    }

    #[test]
    fn rearranged_distance_roygbv_three_times() {
        assert_eq!(103, travel("roygbvroygbvroygbv").rearranged);
    }

    fn my_input() -> Distances {
        let input = std::fs::read_to_string(INPUT).unwrap();
        travel(&input)
    }

    #[test]
    fn part_1_with_my_input() {
        assert_eq!(3963, my_input().original);
    }

    #[test]
    fn part_2_with_my_input() {
        assert_eq!(6427, my_input().rearranged);
    }
}
