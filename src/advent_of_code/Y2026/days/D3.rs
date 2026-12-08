use crate::advent_of_code::day::Day;

const INPUT: &str = "input/advent_of_code/Y2026/D3.txt";

pub struct Day3;

impl Day for Day3 {
    fn run(&self) {
        println!("  │  ├─ Day 3 - Foggy Forest");

        let input = std::fs::read_to_string(INPUT).unwrap();

        let count = count_squares(&input);

        println!("  │  │  ├─  Part 1: {}", count.upright);
        println!("  │  │  └─  Part 2: {}", count.any_rotation);
    }
}

fn count_squares(input: &str) -> SquareCount {
    let grid = Grid::from(input);
    let mut count = SquareCount::default();

    for i in 0..grid.height {
        for j in 0..grid.width {
            if grid.get(j, i).is_none_or(|&v| v != '#') {
                continue;
            }

            for k in i..grid.height {
                for l in j + 1..grid.width {
                    if grid.get(l, k).is_none_or(|&v| v != '#') {
                        continue;
                    }

                    let lu = Point::new(j, i);
                    let ru = Point::new(l, k);
                    let mut vector = ru.delta(&lu);
                    vector.rotate_clockwise();

                    let mut lb = lu;
                    let mut rb = ru;
                    if lb.apply(&vector).is_none() || rb.apply(&vector).is_none() {
                        continue;
                    }

                    if let Some(l) = grid.get(lb.x, lb.y)
                        && *l == '#'
                        && let Some(m) = grid.get(rb.x, rb.y)
                        && *m == '#'
                    {
                        if i == k {
                            count.upright += 1
                        }
                        count.any_rotation += 1
                    }
                }
            }
        }
    }

    count
}

#[derive(Default)]
struct SquareCount {
    upright: usize,
    any_rotation: usize,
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

    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }
}

impl From<&str> for Grid {
    fn from(input: &str) -> Self {
        let inner: Vec<Vec<char>> = input.lines().map(|s| s.chars().collect()).collect();
        let height = inner.len();
        let width = inner[0].len();
        Grid {
            inner,
            height,
            width,
        }
    }
}

#[derive(Copy, Clone)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn new(x: usize, y: usize) -> Self {
        Point { x, y }
    }

    fn delta(&self, other: &Self) -> Vector {
        Vector::new(
            self.x as isize - other.x as isize,
            self.y as isize - other.y as isize,
        )
    }

    fn apply(&mut self, delta: &Vector) -> Option<()> {
        let x = self.x.checked_add_signed(delta.x)?;
        let y = self.y.checked_add_signed(delta.y)?;

        self.x = x;
        self.y = y;
        Some(())
    }
}

struct Vector {
    x: isize,
    y: isize,
}

impl Vector {
    fn new(x: isize, y: isize) -> Self {
        Vector { x, y }
    }

    fn rotate_clockwise(&mut self) {
        let temp_x = self.x;
        self.x = self.y;
        self.y = -temp_x;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(map: &str) -> SquareCount {
        let rows: Vec<&str> = map.split_whitespace().collect();
        count_squares(&rows.join("\n"))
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
        assert_eq!(1, count(map).upright);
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
        assert_eq!(1, count(map).upright);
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
        assert_eq!(1, count(map).upright);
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
        assert_eq!(1, count(map).upright);
    }

    #[test]
    fn two_squares_nested() {
        let map = "
            #..#
            .##.
            .##.
            #..#
        ";
        assert_eq!(2, count(map).upright);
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
        assert_eq!(2, count(map).upright);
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
        assert_eq!(2, count(map).upright);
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
        assert_eq!(2, count(map).upright);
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
        assert_eq!(5, count(map).upright);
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
        assert_eq!(30, count(map).upright);
    }

    #[test]
    fn any_rotation_one_square_at_the_corners() {
        let map = "
            #...#
            .....
            .....
            .....
            #...#
        ";
        assert_eq!(1, count(map).any_rotation);
    }

    #[test]
    fn any_rotation_one_tilted_square() {
        let map = "
            .#...
            ....#
            .....
            #....
            ...#.
        ";
        assert_eq!(1, count(map).any_rotation);
    }

    #[test]
    fn any_rotation_one_diamond() {
        let map = "
            ..#..
            .....
            #...#
            .....
            ..#..
        ";
        assert_eq!(1, count(map).any_rotation);
    }

    #[test]
    fn any_rotation_one_large_tilted_square() {
        let map = "
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        ";
        assert_eq!(1, count(map).any_rotation);
    }

    #[test]
    fn any_rotation_six_squares_in_an_upright_lattice() {
        let map = "
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
        ";
        assert_eq!(6, count(map).any_rotation);
    }

    #[test]
    fn any_rotation_six_squares_in_a_tilted_lattice() {
        let map = "
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
        ";
        assert_eq!(6, count(map).any_rotation);
    }

    #[test]
    fn any_rotation_five_squares_among_other_cells() {
        let map = "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        ";
        assert_eq!(5, count(map).any_rotation);
    }

    #[test]
    fn any_rotation_every_square_in_a_full_map() {
        let map = "
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        ";
        assert_eq!(196, count(map).any_rotation);
    }

    fn my_input() -> SquareCount {
        let input = std::fs::read_to_string(INPUT).unwrap();
        count_squares(&input)
    }

    #[test]
    fn part_1_with_my_input() {
        assert_eq!(279, my_input().upright);
    }

    #[test]
    fn part_2_with_my_input() {
        assert_eq!(1110, my_input().any_rotation);
    }
}
