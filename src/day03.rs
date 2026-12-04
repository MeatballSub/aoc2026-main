const GRID_SIZE: usize = 141;

fn not_blank(line: &&String) -> bool {
    !line.trim().is_empty()
}

struct Grid {
    map: Vec<[u8; GRID_SIZE]>,
    trees: Vec<(u16, u16)>,
    row_offsets: [usize; GRID_SIZE + 1],
}

impl Grid {
    fn is_tree(&self, x: usize, y: usize) -> bool {
        self.map[y][x] != 0
    }

    fn get_trees(&self) -> &Vec<(u16, u16)> {
        &self.trees
    }
}

impl From<&[String]> for Grid {
    fn from(value: &[String]) -> Self {
        let mut map = vec![[0; GRID_SIZE]; GRID_SIZE];
        let mut trees = Vec::new();
        let mut row_offsets = [0; GRID_SIZE + 1];
        let mut row_count = 0;
        let valid_lines = value.iter().filter(not_blank);
        for (y, line) in valid_lines.enumerate() {
            row_count = y + 1;
            row_offsets[y] = trees.len();
            for (x, _) in line.trim().chars().enumerate().filter(|(_, c)| *c == '#') {
                map[y][x] = 1;
                trees.push((x as u16, y as u16));
            }
            row_offsets[y + 1] = trees.len();
        }
        row_offsets[row_count..].fill(trees.len());
        Self {
            map,
            trees,
            row_offsets,
        }
    }
}

fn parse_grid(input: &[String]) -> Grid {
    Grid::from(input)
}

fn count_grid_aligned(grid: &Grid) -> usize {
    let mut count = 0;
    let trees = grid.get_trees();

    for y in 0..GRID_SIZE {
        let row = &trees[grid.row_offsets[y]..grid.row_offsets[y + 1]];
        for (i, &(x, _)) in row.iter().enumerate() {
            let x = x as usize;
            for &(x2, _) in &row[i + 1..] {
                let x2 = x2 as usize;
                let y2 = y + (x2 - x);
                if y2 < GRID_SIZE {
                    count += (grid.is_tree(x, y2) & grid.is_tree(x2, y2)) as usize;
                }
            }
        }
    }

    count
}

fn count_non_grid_aligned(grid: &Grid) -> usize {
    let trees = grid.get_trees();

    let mut count = 0;

    for (i, &(x, y)) in trees.iter().enumerate() {
        let (x, y) = (x as usize, y as usize);
        let last_candidate_row = (y + x).min(GRID_SIZE - 1);
        let end = grid.row_offsets[last_candidate_row + 1];
        for &(x2, y2) in &trees[i + 1..end] {
            let (x2, y2) = (x2 as usize, y2 as usize);
            if x2 <= x {
                continue;
            }

            let dx = x2 - x;
            let y3 = y2 + dx;
            if y3 >= GRID_SIZE {
                continue;
            }

            let dy = y2 - y;
            let x3 = x2 - dy;
            let x4 = x - dy;
            let y4 = y + dx;
            count += (grid.is_tree(x3, y3) & grid.is_tree(x4, y4)) as usize;
        }
    }

    count
}

pub fn part1(input: &[String]) {
    let map = parse_grid(input);
    let count = count_grid_aligned(&map);
    println!("Part 1: {count}");
}

pub fn part2(input: &[String]) {
    let map = parse_grid(input);
    let count = count_non_grid_aligned(&map);
    println!("Part 2: {count}");
}

#[cfg(test)]
mod tests {
    use std::{
        fs::File,
        io::{BufRead, BufReader},
    };

    use itertools::Itertools;

    use crate::read_input;

    use super::*;

    #[test]
    fn test1() {
        let input = "
            #...#
            .....
            .....
            .....
            #...#
        ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(1, count);
    }

    #[test]
    fn test2() {
        let input = "
            .#..#
            .....
            .....
            .#..#
            .....
        ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(1, count);
    }

    #[test]
    fn test3() {
        let input = "
            .....
            .....
            .##..
            .##..
            .....
        ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(1, count);
    }

    #[test]
    fn test4() {
        let input = "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(1, count);
    }

    #[test]
    fn test5() {
        let input = "
            #..#
            .##.
            .##.
            #..#
        ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(2, count);
    }

    #[test]
    fn test6() {
        let input = "
            #...#
            .....
            ..#.#
            .....
            #.#.#
        ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(2, count);
    }

    #[test]
    fn test7() {
        let input = "
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
        ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(2, count);
    }

    #[test]
    fn test8() {
        let input = "
            .##..
            .##.#
            .....
            #.##.
            ..##.
        ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(2, count);
    }

    #[test]
    fn test9() {
        let input = "
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(5, count);
    }

    #[test]
    fn test10() {
        let input = "
            #####
            #####
            #####
            #####
            #####
       ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(30, count);
    }

    #[test]
    fn test11() {
        let input = "
            #...#
            .....
            .....
            .....
            #...#
       ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_non_grid_aligned(&map);

        assert_eq!(1, count);
    }

    #[test]
    fn test12() {
        let input = "
            .#...
            ....#
            .....
            #....
            ...#.
       ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_non_grid_aligned(&map);

        assert_eq!(1, count);
    }

    #[test]
    fn test13() {
        let input = "
            ..#..
            .....
            #...#
            .....
            ..#..
       ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_non_grid_aligned(&map);

        assert_eq!(1, count);
    }

    #[test]
    fn test14() {
        let input = "
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
       ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_non_grid_aligned(&map);

        assert_eq!(1, count);
    }

    #[test]
    fn test15() {
        let input = "
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
       ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_non_grid_aligned(&map);

        assert_eq!(6, count);
    }

    #[test]
    fn test16() {
        let input = "
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
       ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_non_grid_aligned(&map);

        assert_eq!(6, count);
    }

    #[test]
    fn test17() {
        let input = "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
       ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_non_grid_aligned(&map);

        assert_eq!(5, count);
    }

    #[test]
    fn test18() {
        let input = "
            #######
            #######
            #######
            #######
            #######
            #######
            #######
       ";

        let lines = input
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();

        let map = parse_grid(&lines);
        let count = count_non_grid_aligned(&map);

        assert_eq!(196, count);
    }

    #[test]
    fn test_part1() {
        let default_path = format!("input/day03/input.txt");
        let lines = read_input(&default_path);

        let map = parse_grid(&lines);
        let count = count_grid_aligned(&map);

        assert_eq!(392, count);
    }

    #[test]
    fn test_part2() {
        let default_path = format!("input/day03/input.txt");
        let lines = read_input(&default_path);

        let map = parse_grid(&lines);
        let count = count_non_grid_aligned(&map);

        assert_eq!(1976, count);
    }
}
