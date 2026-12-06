use crate::advent_of_code::day::Day;

pub struct Day4;

impl Day for Day4 {
    fn run(&self) {
        println!("  │  ├─ Day 4 - Camp Cleanup");

        let path = "input/advent_of_code/Y2022/D4.txt";
        let input = std::fs::read_to_string(path).unwrap();

        let parse_range = |string: &str| -> (usize, usize) {
            let range_str = string.split_once("-").unwrap();
            (
                range_str.0.parse::<usize>().unwrap(),
                range_str.1.parse::<usize>().unwrap(),
            )
        };

        let res = input
            .lines()
            .map(|line| {
                let (one_str, two_str) = line.split_once(",").unwrap();

                let one_range = parse_range(one_str);
                let two_range = parse_range(two_str);

                (
                    one_range.0 <= two_range.0 && one_range.1 >= two_range.1,
                    two_range.0 <= one_range.0 && two_range.1 >= one_range.1,
                    one_range.0 <= two_range.1 && two_range.0 <= one_range.1,
                )
            })
            .collect::<Vec<_>>();

        println!(
            "  │  │  ├─  Part 1: {}",
            res.iter().filter(|r| r.0 || r.1).count()
        );
        println!("  │  │  └─  Part 2: {}", res.iter().filter(|r| r.2).count());
    }
}
