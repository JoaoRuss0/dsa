use std::collections::HashMap;
use crate::advent_of_code::day::Day;

pub struct Day3;

impl Day for Day3 {
    fn run(&self) {
        println!("  │  ├─ Day 3 - Foggy Forest");

        let path = "input/advent_of_code/Y2026/D3.txt";
        let input = std::fs::read_to_string(path).unwrap();

        let grid = Grid::from(&input);

        println!("  │  │  ├─  Part 1: {}", count_squares(&grid));
        //println!("  │  │  └─  Part 2: {}", );
    }
}

fn count_squares(grid: &Grid) -> usize {
    let mut squares = 0;

    for (i, r) in grid.iter().enumerate() {
        for (j, _) in r.iter().enumerate().filter(|&(_, &c)| c == '#') {
            for (k, _) in r.iter().enumerate().skip(j+1).filter(|&(_, &c)| c == '#') {
                let distance = k - j;
                let candidate_row = i+distance;

                if let Some(l) = grid.get(k, candidate_row) && *l == '#' &&
                    let Some(m) = grid.get(j, candidate_row) && *m == '#'
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

struct Grid {
    inner: Vec<Vec<char>>,
    height: usize,
    width: usize,
}

impl Grid {

    fn get(&self, x: usize, y: usize) -> Option<&char> {
        match x >= self.width || y >= self.height {
            true => None,
            false => Some(&self.inner[y][x]),
        }
    }

    fn iter(&self) -> std::slice::Iter<'_, Vec<char>> {
        self.inner.iter()
    }
}

impl From<&String> for Grid {
    fn from(input: &String) -> Self {
        let inner : Vec<Vec<char>> = input.lines().map(|s| s.chars().collect()).collect();
        let height = inner.len();
        let width = inner[0].len();
        Grid { inner, height, width }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(map: &str) -> usize {
        let rows: Vec<&str> = map.split_whitespace().collect();
        count_squares(&Grid::from(&rows.join("\n")))
    }

    #[test]
    fn one_square_at_the_corners() {
        let map = "
            #...#
            .....
            .....
            .....
            #...#
        ";
        assert_eq!(1, count(map));
    }

    #[test]
    fn one_square_inset() {
        let map = "
            .#..#
            .....
            .....
            .#..#
            .....
        ";
        assert_eq!(1, count(map));
    }

    #[test]
    fn one_square_of_adjacent_cells() {
        let map = "
            .....
            .....
            .##..
            .##..
            .....
        ";
        assert_eq!(1, count(map));
    }

    #[test]
    fn one_square_among_other_cells() {
        let map = "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        ";
        assert_eq!(1, count(map));
    }

    #[test]
    fn two_squares_nested() {
        let map = "
            #..#
            .##.
            .##.
            #..#
        ";
        assert_eq!(2, count(map));
    }

    #[test]
    fn two_squares_sharing_a_corner() {
        let map = "
            #...#
            .....
            ..#.#
            .....
            #.#.#
        ";
        assert_eq!(2, count(map));
    }

    #[test]
    fn two_squares_overlapping() {
        let map = "
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
        ";
        assert_eq!(2, count(map));
    }

    #[test]
    fn two_squares_apart() {
        let map = "
            .##..
            .##.#
            .....
            #.##.
            ..##.
        ";
        assert_eq!(2, count(map));
    }

    #[test]
    fn four_small_squares_and_one_large() {
        let map = "
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        ";
        assert_eq!(5, count(map));
    }

    #[test]
    fn every_square_in_a_full_map() {
        let map = "
            #####
            #####
            #####
            #####
            #####
        ";
        assert_eq!(30, count(map));
    }
}
