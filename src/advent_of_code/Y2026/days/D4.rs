use crate::advent_of_code::day::Day;

const INPUT: &str = "input/advent_of_code/Y2026/D4.txt";

pub struct Day4;

impl Day for Day4 {
    fn run(&self) {
        println!("  │  ├─ Day 4 - Perilous Pier");

        let input = std::fs::read_to_string(INPUT).unwrap();

        println!("  │  │  ├─  Part 1: {}", total_instructions(&input));
        println!("  │  │  └─  Part 2: {}", joined_instructions(&input));
    }
}

fn total_instructions(input: &str) -> usize {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(min_instructions)
        .sum()
}

fn joined_instructions(input: &str) -> usize {
    min_instructions(&input.lines().collect::<String>())
}

fn min_instructions(barcode: &str) -> usize {
    let barcode_s = barcode.as_bytes();
    let len = barcode.len();
    'bump_split_size: for i in 1..=len {
        let mut seen_for_pattern = barcode_s[0..i].to_vec();
        let splits = len.div_ceil(i);

        'verify_splits: for s in 1..splits {
            for (j, seen) in seen_for_pattern.iter_mut().enumerate().take(i) {
                let idx = i * s + j;
                if idx >= len {
                    break 'verify_splits;
                }

                if *seen != b'?' && barcode_s[idx] != b'?' && barcode_s[idx] != *seen {
                    continue 'bump_split_size;
                }

                if barcode_s[idx] != b'?' {
                    *seen = barcode_s[idx];
                }
            }
        }
        return i;
    }

    len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fully_known_barcode() {
        assert_eq!(3, min_instructions("rgbrgbrgbr"));
    }

    #[test]
    fn unknown_first_colour() {
        assert_eq!(2, min_instructions("?rv"));
    }

    #[test]
    fn pattern_cut_off_mid_repeat() {
        assert_eq!(5, min_instructions("o??v???y"));
    }

    #[test]
    fn unknowns_on_both_ends() {
        assert_eq!(4, min_instructions("??bg?v??"));
    }

    #[test]
    fn single_known_colour() {
        assert_eq!(1, min_instructions("??b?????"));
    }

    #[test]
    fn fully_unknown_barcode() {
        assert_eq!(1, min_instructions("???"));
    }

    #[test]
    fn total_of_example() {
        let example = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(16, example.lines().map(min_instructions).sum::<usize>());
    }

    #[test]
    fn one_barcode() {
        let example = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(16, example.lines().map(min_instructions).sum::<usize>());
    }

    fn my_input() -> String {
        std::fs::read_to_string(INPUT).unwrap()
    }

    #[test]
    fn part_1_with_my_input() {
        assert_eq!(7947, total_instructions(&my_input()));
    }

    #[test]
    fn part_2_with_my_input() {
        assert_eq!(1759, joined_instructions(&my_input()));
    }
}
