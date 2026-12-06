use crate::advent_of_code::day::Day;

pub struct Day8;

impl Day for Day8 {
    fn run(&self) {
        println!("  │  ├─ Day 8 - Treetop Tree House");

        let path = "input/advent_of_code/Y2022/D8.txt";
        let input = std::fs::read_to_string(path).unwrap();

        let forest = input
            .lines()
            .map(|l| {
                l.chars()
                    .map(|c| c.to_digit(10).unwrap() as i32)
                    .collect::<Vec<i32>>()
            })
            .collect::<Vec<Vec<i32>>>();

        println!("  │  │  ├─  Part 1: {}", sweep(&forest));
        //println!("  │  │  └─  Part 2: {}", );
    }
}

fn sweep(forest: &[Vec<i32>]) -> usize {
    let height = forest.len();
    let width = forest[0].len();

    let mut visible = vec![false; width * height];
    let mut tallest = vec![-1i32; height];

    let mut count = 0;

    for i in 0..height {
        for j in 0..width {
            if forest[i][j] > tallest[i] {
                if !visible[i * width + j] {
                    count += 1;
                    visible[i * width + j] = true;
                }
                tallest[i] = forest[i][j];
            }
        }
    }

    tallest = vec![-1i32; height];
    for i in 0..height {
        for j in (0..width).rev() {
            if forest[i][j] > tallest[i] {
                if !visible[i * width + j] {
                    count += 1;
                    visible[i * width + j] = true;
                }
                tallest[i] = forest[i][j];
            }
        }
    }

    tallest = vec![-1i32; width];
    for j in 0..width {
        for i in 0..height {
            if forest[i][j] > tallest[j] {
                if !visible[i * width + j] {
                    count += 1;
                    visible[i * width + j] = true;
                }
                tallest[j] = forest[i][j];
            }
        }
    }

    tallest = vec![-1i32; width];
    for j in 0..width {
        for i in (0..height).rev() {
            if forest[i][j] > tallest[j] {
                if !visible[i * width + j] {
                    count += 1;
                    visible[i * width + j] = true;
                }
                tallest[j] = forest[i][j];
            }
        }
    }

    count
}
