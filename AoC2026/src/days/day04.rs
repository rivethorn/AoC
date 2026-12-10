use std::fs;

fn parse_input() -> String {
    fs::read_to_string("inputs/day04.txt").expect("Should have been able to read the file")
}

fn minimum_instructions(barcode: &[u8]) -> usize {
    if barcode.is_empty() {
        return 0;
    }
    for period in 1..=barcode.len() {
        let mut expected = vec![None; period];
        let valid = barcode.iter().enumerate().all(|(idx, &color)| {
            if color == b'?' {
                return true;
            }
            let slot = &mut expected[idx % period];
            match slot {
                None => {
                    *slot = Some(color);
                    true
                }
                Some(previous) => *previous == color,
            }
        });
        if valid {
            return period;
        }
    }
    barcode.len()
}

fn part1(input: &str) {
    println!("Day 4, Part 1");
    let total: usize = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| minimum_instructions(line.as_bytes()))
        .sum();
    super::print_answer("Total instructions required", total);
}

fn part2(input: &str) {
    println!("Day 4, Part 2");
    let barcode: Vec<_> = input
        .bytes()
        .filter(|&byte| byte != b'\n' && byte != b'\r')
        .collect();
    let total = minimum_instructions(&barcode);
    super::print_answer("Minimum instructions required", total);
}

pub fn run(part: Option<u8>) {
    let input = parse_input();
    match part {
        Some(1) => part1(&input),
        Some(2) => part2(&input),
        None => {
            part1(&input);
            part2(&input);
        }
        _ => super::invalid_part(),
    }
}

#[cfg(test)]
mod tests {
    use super::minimum_instructions;

    #[test]
    fn finds_smallest_repeating_period() {
        assert_eq!(minimum_instructions(b"ABABAB"), 2);
        assert_eq!(minimum_instructions(b"ABCABC"), 3);
    }

    #[test]
    fn wildcards_do_not_add_constraints() {
        assert_eq!(minimum_instructions(b"??"), 1);
        assert_eq!(minimum_instructions(b"A?A"), 1);
        assert_eq!(minimum_instructions(b"A?B"), 3);
    }

    #[test]
    fn handles_empty_barcode() {
        assert_eq!(minimum_instructions(b""), 0);
    }
}
