use crate::flip_flop::puzzle::Puzzle;
use std::collections::HashMap;
use std::fmt::Display;
use std::hash::{Hash, Hasher};

pub struct Puzzle3;

impl Puzzle for Puzzle3 {
    fn run(&self) {
        println!("  │  ├─ Puzzle 3: Bush Salesman");

        let path = "input/flip_flop/Y2025/P3.txt";
        let input = std::fs::read_to_string(path).unwrap();

        let bushes: Vec<Rgb> = input
            .lines()
            .map(|l| {
                let split = l.split(",").collect::<Vec<&str>>();
                Rgb::new(split[0], split[1], split[2])
            })
            .collect();

        let mut counts = HashMap::new();
        bushes.iter().for_each(|b| {
            *counts.entry(b).or_insert(0) += 1;
        });

        println!(
            "  │  │  ├─  Part 1: {}",
            counts
                .into_iter()
                .max_by_key(|(_, count)| *count)
                .unwrap()
                .0
        );

        println!(
            "  │  │  ├─  Part 2: {}",
            bushes
                .iter()
                .filter(|b| b.category == Category::Green)
                .count()
        );

        println!(
            "  │  │  └─  Part 3: {}",
            bushes
                .iter()
                .map(|b| b.category.pointers() as u64)
                .sum::<u64>()
        );
    }
}

#[derive(Debug, Eq)]
enum Category {
    Red,
    Green,
    Blue,
    Special,
}

impl Category {
    fn pointers(&self) -> u8 {
        match self {
            Category::Red => 5,
            Category::Green => 2,
            Category::Blue => 4,
            Category::Special => 10,
        }
    }
}

impl PartialEq<Self> for Category {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

#[derive(Eq, Debug)]
struct Rgb {
    r: u16,
    g: u16,
    b: u16,
    category: Category,
}

impl Rgb {
    fn new(r: &str, g: &str, b: &str) -> Self {
        let category: Category = if r == g || r == b || g == b {
            Category::Special
        } else if r > g && r > b {
            Category::Red
        } else if g > r && g > b {
            Category::Green
        } else {
            Category::Blue
        };

        Self {
            r: r.parse::<u16>().unwrap(),
            g: g.parse::<u16>().unwrap(),
            b: b.parse::<u16>().unwrap(),
            category,
        }
    }
}

impl PartialEq for Rgb {
    fn eq(&self, other: &Self) -> bool {
        self.r == other.r && self.g == other.g && self.b == other.b
    }
}

impl Hash for Rgb {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.r.hash(state);
        self.g.hash(state);
        self.b.hash(state);
    }
}

impl Display for Rgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{},{}", self.r, self.g, self.b)
    }
}
