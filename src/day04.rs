const MAX_LINE_LENGTH: usize = 8;
const MAX_BARCODE_LENGTH: usize = 20000;

fn validate_period_length(barcode: &[u8], period: usize, instructions: &mut [Option<u8>]) -> bool {
    instructions[..period].fill(None);

    barcode
        .iter()
        .enumerate()
        .filter(|(_, c)| **c != b'?')
        .all(|(position, color)| *instructions[position % period].get_or_insert(*color) == *color)
}

fn minimum_instruction_count(barcode: &str) -> usize {
    let barcode = barcode.as_bytes();
    let mut instructions = [None; MAX_LINE_LENGTH];

    let result = (1..barcode.len())
        .find(|&period| validate_period_length(barcode, period, &mut instructions));

    result.unwrap_or(barcode.len())
}

fn quick_check(barcode: &[u8], period: usize) -> bool {
    barcode[0..barcode.len() - period]
        .iter()
        .enumerate()
        .filter(|(_, c)| **c != b'?')
        .all(|(i, left)| {
            let right = barcode[i + period];
            right == b'?' || *left == right
        })
}

fn solve1(input: &[String]) -> usize {
    input
        .iter()
        .map(|barcode| minimum_instruction_count(barcode))
        .sum()
}

fn solve2(input: &[String]) -> usize {
    let barcode: Vec<u8> = input.iter().flat_map(|line| line.trim().bytes()).collect();

    let mut instructions = [None; MAX_BARCODE_LENGTH];

    let result = (1..barcode.len()).find(|&period| {
        quick_check(&barcode, period) && validate_period_length(&barcode, period, &mut instructions)
    });

    result.unwrap_or(barcode.len())
}

pub fn part1(input: &[String]) {
    let instruction_count = solve1(input);
    println!("Part 1: {instruction_count}");
}

pub fn part2(input: &[String]) {
    let instruction_count = solve2(input);
    println!("Part 2: {instruction_count}");
}

#[cfg(test)]
mod tests {
    use crate::{
        day04::{minimum_instruction_count, solve1, solve2},
        read_input,
    };

    #[test]
    fn test_minimum_instruction_count() {
        let test_cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (input, expected) in test_cases {
            let actual = minimum_instruction_count(input);
            assert_eq!(
                actual, expected,
                "test case {input}, expected: {expected}, actual: {actual}"
            );
        }
    }

    #[test]
    fn test_part1() {
        let default_path = format!("input/day04/input.txt");
        let lines = read_input(&default_path);
        let actual = solve1(&lines);

        assert_eq!(8144, actual);
    }

    #[test]
    fn test_part2() {
        let default_path = format!("input/day04/input.txt");
        let lines = read_input(&default_path);
        let actual = solve2(&lines);

        assert_eq!(1932, actual);
    }
}
