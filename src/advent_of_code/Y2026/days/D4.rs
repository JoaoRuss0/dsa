use std::process::id;
use crate::advent_of_code::day::Day;

pub struct Day4;

impl Day for Day4 {
    fn run(&self) {
        println!("  │  ├─ Day 4 - Perilous Pier");

        let path = "input/advent_of_code/Y2026/D4.txt";
        let input = std::fs::read_to_string(path).unwrap();

        println!("  │  │  ├─  Part 1: {}", input.lines().filter(|l| !l.is_empty()).map(min_instructions).sum::<usize>());
        //println!("  │  │  └─  Part 2: {}", );
    }
}

fn min_instructions(barcode: &str) -> usize {

    let barcode_s = barcode.as_bytes();
    let len = barcode.len();
    'bump_split_size: for i in 1..=len {

        let mut chars_for_pos = vec![0; i];
        (0..i).into_iter().for_each(|j| {chars_for_pos[j] += barcode_s[j];});

        let splits = len.div_ceil(i);

        'verify_splits: for s in 1..splits {
            for j in 0..i {
                let idx = i*s + j;
                if idx >= len { break 'verify_splits; }

                if !(chars_for_pos[j] == '?' as u8 || barcode_s[idx] == '?' as u8 || barcode_s[idx] == chars_for_pos[j]) {
                    continue 'bump_split_size;
                }

                if barcode_s[idx] != '?' as u8 {
                    chars_for_pos[j] = barcode_s[idx];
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
}
