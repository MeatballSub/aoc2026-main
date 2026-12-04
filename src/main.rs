use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
    time::{Duration, Instant},
};

use itertools::Itertools;

mod day01;
mod day02;
mod day03;
mod day04;
mod util;

struct Totals {
    count: u128,
    total: u128,
    min_dur: Duration,
    min_run: (usize, usize),
    max_dur: Duration,
    max_run: (usize, usize),
}

impl Default for Totals {
    fn default() -> Self {
        Self {
            count: 0,
            total: 0,
            min_dur: Duration::MAX,
            min_run: (0, 0),
            max_dur: Duration::ZERO,
            max_run: (0, 0),
        }
    }
}

type Day = (usize, Vec<fn(&[String])>);

fn main() {
    let args: Vec<String> = env::args().collect();
    let days: Vec<Day> = vec![
        (
            1,
            vec![
                day01::brian::part1,
                day01::brian::part2,
                day01::kevin::part1,
                day01::kevin::part2,
                day01::man_eating_ape::part1,
                day01::man_eating_ape::part2,
                day01::andrew::part1,
                day01::andrew::part2,
            ],
        ),
        (2, vec![day02::part1, day02::part2]),
        (3, vec![day03::part1, day03::part2]),
        (4, vec![day04::part1, day04::part2]),
        // Day List End
    ];
    if args.len() > 1 {
        let index = args[1].parse::<usize>().expect("day number") - 1;
        run(days[index].clone(), args.get(2));
    } else {
        let totals: Totals = days.into_iter().flat_map(|day| run(day, None)).fold(
            Totals::default(),
            |mut acc, (day, part, dur)| {
                acc.count += 1;
                acc.total += dur.as_nanos();
                if dur < acc.min_dur {
                    acc.min_dur = dur;
                    acc.min_run = (day, part);
                }
                if dur > acc.max_dur {
                    acc.max_dur = dur;
                    acc.max_run = (day, part);
                }
                acc
            },
        );
        let (min_day, min_part) = totals.min_run;
        print!("Fastest was day {min_day} part {min_part} at ");
        print_duration(totals.min_dur);
        let (max_day, max_part) = totals.max_run;
        print!("Slowest was day {max_day} part {max_part} at ");
        print_duration(totals.max_dur);
        print!("Total was ");
        print_duration(Duration::from_nanos(totals.total as u64));
        print!("Average was ");
        print_duration(Duration::from_nanos((totals.total / totals.count) as u64));
    }
}

fn run((number, parts): Day, input_file: Option<&String>) -> Vec<(usize, usize, Duration)> {
    println!("Day {}", number);
    let default_path = format!("input/day{number:0>2}/input.txt");
    let input = read_input(input_file.unwrap_or(&default_path));
    parts
        .iter()
        .enumerate()
        .map(|(part, func)| {
            let start = Instant::now();
            func(&input);
            (number, part + 1, print_duration_since(start))
        })
        .collect()
}

fn print_duration_since(start: Instant) -> Duration {
    let end = Instant::now();
    let duration = end.duration_since(start);
    print_duration(duration);
    duration
}

fn print_duration(duration: Duration) {
    let total_seconds = duration.as_secs();
    let minutes = total_seconds / 3600;
    let seconds = total_seconds % 60;
    let micros = duration.subsec_micros();
    let millis = micros / 1000;

    if minutes > 0 {
        println!("{}m{}s", minutes, seconds)
    } else if seconds > 0 {
        println!("{}.{:03}s", seconds, millis)
    } else if millis > 0 {
        println!("{}.{:03}ms", millis, micros)
    } else {
        println!("{}μs", micros)
    }
}

fn read_input(file_path: &String) -> Vec<String> {
    let file = File::open(file_path).expect("problem opeining file");
    let reader = BufReader::new(file);
    reader.lines().try_collect().expect("problem reading input")
}
