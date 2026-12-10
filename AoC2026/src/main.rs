pub mod days;

use clap::{
    Parser,
    builder::{Styles, styling::AnsiColor},
};
use days::*;
use std::time::Instant;

const STYLE: Styles = Styles::styled()
    .header(AnsiColor::Green.on_default().bold())
    .usage(AnsiColor::Green.on_default().bold())
    .literal(AnsiColor::Cyan.on_default().bold())
    .placeholder(AnsiColor::Green.on_default())
    .error(AnsiColor::Red.on_default().bold())
    .valid(AnsiColor::Green.on_default())
    .invalid(AnsiColor::Red.on_default());

#[derive(Parser, Debug)]
#[command(about, long_about = None, styles = STYLE)]
struct Args {
    #[arg(help = "Which day?", value_parser = clap::value_parser!(u8).range(1..=10))]
    day: u8,
    #[arg(short, long, help = "Which part?", value_parser = clap::value_parser!(u8).range(1..=2))]
    part: Option<u8>,
}

fn main() {
    let start = Instant::now();
    let args = Args::parse();

    match args.day {
        1 => day01::run(args.part),
        2 => day02::run(args.part),
        3 => day03::run(args.part),
        4 => day04::run(args.part),
        5 => day05::run(args.part),
        6 => day06::run(args.part),
        7 => day07::run(args.part),
        8 => day08::run(args.part),
        9 => day09::run(args.part),
        10 => day10::run(args.part),
        _ => unreachable!(),
    }

    println!("Execution time: {:.3?}", start.elapsed());
}
