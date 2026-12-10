pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;

use std::fmt::Display;

pub(crate) fn print_answer(label: &str, answer: impl Display) {
    println!(
        "{label}: {}{}{}{}",
        ansicodes::BOLD,
        ansicodes::BRIGHT_GREEN,
        answer,
        ansicodes::RESET
    );
}

pub(crate) fn invalid_part() -> ! {
    eprintln!("invalid part");
    std::process::exit(2);
}
