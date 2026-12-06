use crate::advent_of_code::day::Day;
use std::cmp::min;

pub struct Day5;

impl Day for Day5 {
    fn run(&self) {
        println!("  │  ├─ Day 5 - Supply Stacks");

        let path = "input/advent_of_code/Y2022/D5.txt";
        let input = std::fs::read_to_string(path).unwrap();

        let (start_state, moves_str) = input.split_once("\n\n").unwrap();
        let mut crates = CrateStacks::from(start_state);
        let moves = moves_str.lines().map(Move::from).collect::<Vec<Move>>();
        moves.iter().for_each(|m| {
            crates.move_single(m);
        });
        println!("  │  │  ├─  Part 1: {}", crates.header());

        crates = CrateStacks::from(start_state);
        moves.iter().for_each(|m| {
            crates.move_batch(m);
        });
        println!("  │  │  └─  Part 2: {}", crates.header());
    }
}

#[derive(Debug)]
struct CrateStacks {
    stacks: Vec<Vec<char>>,
}

impl CrateStacks {
    fn move_single(&mut self, to_apply: &Move) {
        for _ in 0..to_apply.quantity {
            if self.stacks[to_apply.from].is_empty() {
                return;
            }
            let value = self.stacks[to_apply.from].pop().unwrap();
            self.stacks[to_apply.to].push(value);
        }
    }

    fn move_batch(&mut self, to_apply: &Move) {
        let remaining = self.stacks[to_apply.from].len();
        let move_quantity = min(to_apply.quantity, remaining);

        let mut move_stack = Vec::new();
        (0..move_quantity).for_each(|_| move_stack.push(self.stacks[to_apply.from].pop().unwrap()));
        (0..move_quantity).for_each(|_| self.stacks[to_apply.to].push(move_stack.pop().unwrap()));
    }

    fn header(self) -> String {
        self.stacks
            .iter()
            .map(|s| s.last().unwrap())
            .collect::<String>()
    }
}

impl From<&str> for CrateStacks {
    fn from(input: &str) -> CrateStacks {
        let mut lines = input.lines().rev();
        let stacks_count = lines
            .next()
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap()
            .parse::<usize>()
            .unwrap();

        let mut cranes = CrateStacks { stacks: Vec::new() };
        (0..stacks_count).for_each(|_| {
            cranes.stacks.push(Vec::new());
        });

        lines.for_each(|l| {
            l.chars()
                .collect::<Vec<char>>()
                .chunks(4)
                .enumerate()
                .filter(|&(_, j)| !j[1].is_whitespace())
                .for_each(|(i, j)| cranes.stacks[i].push(j[1]))
        });

        cranes
    }
}

#[derive(Debug)]
struct Move {
    quantity: usize,
    from: usize,
    to: usize,
}

impl From<&str> for Move {
    fn from(s: &str) -> Self {
        let split = s.split_whitespace().collect::<Vec<&str>>();
        Self {
            quantity: split[1].parse::<usize>().unwrap(),
            from: split[3].parse::<usize>().unwrap() - 1,
            to: split[5].parse::<usize>().unwrap() - 1,
        }
    }
}
