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
    sort_frequencies(counts)
}

fn sort_frequencies(counts: HashMap<i64, usize>) -> Vec<(i64, usize)> {
    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(number, count)| (count, number));
    entries
}

fn part1_result(entries: &[(i64, usize)]) -> i64 {
    entries.iter().rev().take(3).map(|&(n, _)| n).product()
}

fn part2_result(entries: &[(i64, usize)]) -> i64 {
    entries.iter().take(3).map(|&(n, _)| n).product()
}

fn part1(entries: &[(i64, usize)]) {
    println!("Day 1, Part 1");
    let result = part1_result(entries);
    super::print_answer("The result is", result);
}

fn part2(entries: &[(i64, usize)]) {
    println!("Day 1, Part 2");
    let result = part2_result(entries);
    super::print_answer("The result is", result);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_most_and_least_frequent_numbers() {
        let entries = sort_frequencies(HashMap::from([(1, 3), (2, 1), (3, 2), (4, 2)]));

        assert_eq!(part1_result(&entries), 12);
        assert_eq!(part2_result(&entries), 24);
    }

    #[test]
    fn fewer_than_three_entries_uses_available_numbers() {
        let entries = sort_frequencies(HashMap::from([(7, 1), (3, 4)]));

        assert_eq!(part1_result(&entries), 21);
        assert_eq!(part2_result(&entries), 21);
    }
}
