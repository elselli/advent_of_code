use std::{fs, time::Instant};

use clap::{Parser, Subcommand};
mod year2025day1;
mod year2026day1;
mod year2026day10;
mod year2026day11;
mod year2026day12;
mod year2026day2;
mod year2026day3;
mod year2026day4;
mod year2026day5;
mod year2026day6;
mod year2026day7;
mod year2026day8;
mod year2026day9;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    All,
    Day {
        #[arg(short, default_value_t = 2026)]
        year: u16,
        #[arg(short)]
        day: u8,
    },
}

fn print_2025_day(day: u8) {
    println!("year 2026 day {}", day);
    let data = fs::read_to_string(format!("data/year2025day{}.txt", day)).unwrap();
    match day {
        1 => {
            println!("part1: {}", year2025day1::part1(&data));
            println!("part2: {}", year2025day1::part2(&data));
        }
        _ => {}
    }
}
fn print_2026_day(day: u8) {
    let start_timestamp = Instant::now();
    println!("year 2026 day {}", day);
    let data = fs::read_to_string(format!("data/year2026day{}.txt", day)).unwrap();
    match day {
        1 => {
            println!("part1: {}", year2026day1::part1(&data));
            println!("part2: {}", year2026day1::part2(&data));
        }
        2 => {
            println!("part1: {}", year2026day2::part1(&data));
            println!("part2: {}", year2026day2::part2(&data));
        }
        3 => {
            println!("part1: {}", year2026day3::part1(&data));
            println!("part2: {}", year2026day3::part2(&data));
        }
        4 => {
            println!("part1: {}", year2026day4::part1(&data));
            println!("part2: {}", year2026day4::part2(&data));
        }
        5 => {
            println!("part1: {}", year2026day5::part1(&data));
            println!("part2: {}", year2026day5::part2(&data));
        }
        6 => {
            println!("part1: {}", year2026day6::part1(&data));
            println!("part2: {}", year2026day6::part2(&data));
        }
        7 => {
            println!("part1: {}", year2026day7::part1(&data));
            println!("part2: {}", year2026day7::part2(&data));
        }
        8 => {
            println!("part1: {}", year2026day8::part1(&data));
            println!("part2: {}", year2026day8::part2(&data));
        }
        9 => {
            println!("part1: {}", year2026day9::part1(&data));
            println!("part2: {}", year2026day9::part2(&data));
        }
        10 => {
            println!("part1: {}", year2026day10::part1(&data));
            println!("part2: {}", year2026day10::part2(&data));
        }
        11 => {
            println!("part1: {}", year2026day11::part1(&data));
            println!("part2: {}", year2026day11::part2(&data));
        }
        12 => {
            println!("part1: {}", year2026day12::part1(&data));
            println!("part2: {}", year2026day12::part2(&data));
        }
        _ => {}
    }
    println!(
        "elapsed: {:.2} ms",
        start_timestamp.elapsed().as_nanos() as f64 / 1e6
    );
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::All => {
            for day in 1..=12 {
                print_2026_day(day)
            }
        }
        Commands::Day { year, day } => match year {
            2025 => print_2025_day(day),
            2026 => print_2026_day(day),
            _ => {}
        },
    };
}
