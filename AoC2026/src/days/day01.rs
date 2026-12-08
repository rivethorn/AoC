use std::collections::HashMap;
use std::fs;

fn parse_input() -> Vec<i64> {
    fs::read_to_string("inputs/day01.txt")
        .expect("Should have been able to read the file")
        .lines()
        .map(|line| line.trim().parse().expect("Invalid number"))
        .collect()
}

fn frequencies() -> Vec<(i64, usize)> {
    let mut counts = HashMap::new();
    for number in parse_input() {
        *counts.entry(number).or_insert(0) += 1;
    }
    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(number, count)| (count, number));
    entries
}

fn part1(entries: &[(i64, usize)]) {
    println!("Day 1, Part 1");
    let result: i64 = entries.iter().rev().take(3).map(|&(n, _)| n).product();
    println!("The result is {result}");
}

fn part2(entries: &[(i64, usize)]) {
    println!("Day 1, Part 2");
    let result: i64 = entries.iter().take(3).map(|&(n, _)| n).product();
    println!("The result is {result}");
}

pub fn run(part: Option<u8>) {
    let entries = frequencies();
    match part {
        Some(1) => part1(&entries),
        Some(2) => part2(&entries),
        None => {
            part1(&entries);
            part2(&entries);
        }
        _ => super::invalid_part(),
    }
}
