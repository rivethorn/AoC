use std::collections::{HashSet, VecDeque};
use std::fs;

const MAX_VALUE: usize = 9999;

#[derive(Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

fn parse_input() -> Vec<Button> {
    let input =
        fs::read_to_string("inputs/day05.txt").expect("Should have been able to read the file");
    input
        .split_whitespace()
        .map(|token| {
            let token = token
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .expect("Malformed button");
            if token == "oct" {
                Button::Octal
            } else if token == "bksp" {
                Button::Backspace
            } else if let Some(value) = token.strip_prefix('*') {
                Button::Multiply(value.parse().expect("Invalid multiplier"))
            } else if let Some(value) = token.strip_prefix('/') {
                Button::Divide(value.parse().expect("Invalid divisor"))
            } else if let Some((from, to)) = token.split_once("->") {
                Button::Replace(
                    from.parse().expect("Invalid replacement source"),
                    to.parse().expect("Invalid replacement target"),
                )
            } else {
                Button::Append(token.parse().expect("Invalid appended digits"))
            }
        })
        .collect()
}

fn apply_button(value: usize, button: Button) -> usize {
    match button {
        Button::Append(digit) => {
            if value == 0 {
                digit
            } else {
                value * 10 + digit
            }
        }
        Button::Multiply(factor) => value * factor,
        Button::Divide(divisor) => value.checked_div(divisor).unwrap_or(value),
        Button::Replace(from, to) => {
            if value == 0 {
                return if from == 0 { to } else { 0 };
            }
            let mut result = 0;
            let mut place = 1;
            let mut remaining = value;
            while remaining > 0 {
                let digit = remaining % 10;
                result += if digit == from { to } else { digit } * place;
                place *= 10;
                remaining /= 10;
            }
            result
        }
        Button::Octal => {
            let mut result = 0;
            let mut place = 1;
            let mut remaining = value;
            while remaining > 0 {
                result += (remaining % 8) * place;
                place *= 10;
                remaining /= 8;
            }
            result
        }
        Button::Backspace => value / 10,
    }
}

fn reachable_after(buttons: &[Button], steps: usize) -> usize {
    let mut visited = HashSet::from([0usize]);
    let mut frontier = vec![0usize];

    for _ in 0..steps {
        let mut next = Vec::new();
        for value in frontier {
            for &button in buttons {
                let result = apply_button(value, button);
                if visited.insert(result) {
                    next.push(result);
                }
            }
        }
        frontier = next;
    }
    visited.into_iter().sum()
}

fn reachable_total(buttons: &[Button]) -> usize {
    let mut visited = vec![false; MAX_VALUE + 1];
    let mut queue = VecDeque::from([0usize]);
    visited[0] = true;

    while let Some(value) = queue.pop_front() {
        for &button in buttons {
            let result = apply_button(value, button);
            let result = if result > MAX_VALUE { value } else { result };
            if !visited[result] {
                visited[result] = true;
                queue.push_back(result);
            }
        }
    }
    visited
        .iter()
        .enumerate()
        .filter_map(|(value, &seen)| seen.then_some(value))
        .sum()
}

fn part1(buttons: &[Button]) {
    println!("Day 5, Part 1");
    let total = reachable_after(buttons, 3);
    super::print_answer("Sum of reachable numbers", total);
}

fn part2(buttons: &[Button]) {
    println!("Day 5, Part 2");
    let total = reachable_total(buttons);
    super::print_answer("Sum of reachable numbers", total);
}

pub fn run(part: Option<u8>) {
    let buttons = parse_input();
    match part {
        Some(1) => part1(&buttons),
        Some(2) => part2(&buttons),
        None => {
            part1(&buttons);
            part2(&buttons);
        }
        _ => super::invalid_part(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_basic_buttons() {
        assert_eq!(apply_button(12, Button::Append(3)), 123);
        assert_eq!(apply_button(12, Button::Multiply(3)), 36);
        assert_eq!(apply_button(12, Button::Divide(5)), 2);
        assert_eq!(apply_button(120, Button::Replace(2, 7)), 170);
        assert_eq!(apply_button(8, Button::Octal), 10);
        assert_eq!(apply_button(120, Button::Backspace), 12);
    }

    #[test]
    fn sums_numbers_after_three_steps() {
        assert_eq!(reachable_after(&[Button::Append(1)], 3), 123);
        assert_eq!(reachable_after(&[Button::Multiply(2)], 3), 0);
    }

    #[test]
    fn caps_part_two_reachability() {
        assert_eq!(reachable_total(&[Button::Multiply(2)]), 0);
    }
}
