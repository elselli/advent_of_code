use std::fs;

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
    Current,
    Year2025Day1Part1,
    Year2025Day1Part2,
    Year2026Day1Part1,
    Year2026Day1Part2,
    Year2026Day2Part1,
    Year2026Day2Part2,
    Year2026Day3Part1,
    Year2026Day3Part2,
    Year2026Day4Part1,
    Year2026Day4Part2,
    Year2026Day5Part1,
    Year2026Day5Part2,
    Year2026Day6Part1,
    Year2026Day6Part2,
    Year2026Day7Part1,
    Year2026Day7Part2,
    Year2026Day8Part1,
    Year2026Day8Part2,
    Year2026Day9Part1,
    Year2026Day9Part2,
    Year2026Day10Part1,
    Year2026Day10Part2,
    Year2026Day11Part1,
    Year2026Day11Part2,
    Year2026Day12Part1,
    Year2026Day12Part2,
}

fn main() {
    let cli = Cli::parse();
    let answer = match cli.command {
        Commands::Current => {
            year2026day4::part1(&fs::read_to_string("data/year2026day4.txt").unwrap())
        }
        Commands::Year2025Day1Part1 => {
            year2025day1::part1(&fs::read_to_string("data/year2025day1.txt").unwrap())
        }
        Commands::Year2025Day1Part2 => {
            year2025day1::part2(&fs::read_to_string("data/year2025day1.txt").unwrap())
        }
        Commands::Year2026Day1Part1 => {
            year2026day1::part1(&fs::read_to_string("data/year2026day1.txt").unwrap())
        }
        Commands::Year2026Day1Part2 => {
            year2026day1::part2(&fs::read_to_string("data/year2026day1.txt").unwrap())
        }
        Commands::Year2026Day2Part1 => {
            year2026day2::part1(&fs::read_to_string("data/year2026day2.txt").unwrap())
        }
        Commands::Year2026Day2Part2 => {
            year2026day2::part2(&fs::read_to_string("data/year2026day2.txt").unwrap())
        }
        Commands::Year2026Day3Part1 => {
            year2026day3::part1(&fs::read_to_string("data/year2026day3.txt").unwrap())
        }
        Commands::Year2026Day3Part2 => {
            year2026day3::part2(&fs::read_to_string("data/year2026day3.txt").unwrap())
        }
        Commands::Year2026Day4Part1 => {
            year2026day4::part1(&fs::read_to_string("data/year2026day4.txt").unwrap())
        }
        Commands::Year2026Day4Part2 => {
            year2026day4::part2(&fs::read_to_string("data/year2026day4.txt").unwrap())
        }
        Commands::Year2026Day5Part1 => {
            year2026day5::part1(&fs::read_to_string("data/year2026day5.txt").unwrap())
        }
        Commands::Year2026Day5Part2 => {
            year2026day5::part2(&fs::read_to_string("data/year2026day5.txt").unwrap())
        }
        Commands::Year2026Day6Part1 => {
            year2026day6::part1(&fs::read_to_string("data/year2026day6.txt").unwrap())
        }
        Commands::Year2026Day6Part2 => {
            year2026day6::part2(&fs::read_to_string("data/year2026day6.txt").unwrap())
        }
        Commands::Year2026Day7Part1 => {
            year2026day7::part1(&fs::read_to_string("data/year2026day7.txt").unwrap())
        }
        Commands::Year2026Day7Part2 => {
            year2026day7::part2(&fs::read_to_string("data/year2026day7.txt").unwrap())
        }
        Commands::Year2026Day8Part1 => {
            year2026day8::part1(&fs::read_to_string("data/year2026day8.txt").unwrap())
        }
        Commands::Year2026Day8Part2 => {
            year2026day8::part2(&fs::read_to_string("data/year2026day8.txt").unwrap())
        }
        Commands::Year2026Day9Part1 => {
            year2026day9::part1(&fs::read_to_string("data/year2026day9.txt").unwrap())
        }
        Commands::Year2026Day9Part2 => {
            year2026day9::part2(&fs::read_to_string("data/year2026day9.txt").unwrap())
        }
        Commands::Year2026Day10Part1 => {
            year2026day10::part1(&fs::read_to_string("data/year2026day10.txt").unwrap())
        }
        Commands::Year2026Day10Part2 => {
            year2026day10::part2(&fs::read_to_string("data/year2026day10.txt").unwrap())
        }
        Commands::Year2026Day11Part1 => {
            year2026day11::part1(&fs::read_to_string("data/year2026day11.txt").unwrap())
        }
        Commands::Year2026Day11Part2 => {
            year2026day11::part2(&fs::read_to_string("data/year2026day11.txt").unwrap())
        }
        Commands::Year2026Day12Part1 => {
            year2026day12::part1(&fs::read_to_string("data/year2026day12.txt").unwrap())
        }
        Commands::Year2026Day12Part2 => {
            year2026day12::part2(&fs::read_to_string("data/year2026day12.txt").unwrap())
        }
    };
    println!("Answer: {}", answer);
}
