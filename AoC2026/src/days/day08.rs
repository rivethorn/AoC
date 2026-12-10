use std::fs;

struct Parameters {
    seed: String,
    password_start: u128,
    password_length: usize,
}

fn length_after(seed_length: u128, steps: u128) -> Option<u128> {
    seed_length.checked_add(steps.checked_mul(steps.checked_add(1)?)? / 2)
}

fn character_at(seed: &[char], mut index: u128) -> Result<char, String> {
    let seed_length = seed.len() as u128;
    loop {
        if index < seed_length {
            return Ok(seed[index as usize]);
        }

        let mut upper = 1u128;
        while length_after(seed_length, upper)
            .ok_or_else(|| "Generated string length overflowed".to_string())?
            <= index
        {
            upper = upper
                .checked_mul(2)
                .ok_or_else(|| "Extension step overflowed".to_string())?;
        }

        let mut lower = 0u128;
        while lower + 1 < upper {
            let middle = lower + (upper - lower) / 2;
            let length = length_after(seed_length, middle)
                .ok_or_else(|| "Generated string length overflowed".to_string())?;
            if length > index {
                upper = middle;
            } else {
                lower = middle;
            }
        }

        let step = upper;
        let previous_length = length_after(seed_length, step - 1)
            .ok_or_else(|| "Generated string length overflowed".to_string())?;
        let source_length = step
            .checked_mul(2)
            .and_then(|length| length.checked_sub(1))
            .ok_or_else(|| "Extension step overflowed".to_string())?;
        if source_length > previous_length {
            return Err(format!(
                "Seed is too short to perform extension step {step}"
            ));
        }

        let offset = index - previous_length;
        index = source_length - 1 - offset;
    }
}

fn parse_input(input: &str) -> Result<Parameters, String> {
    let mut seed = None;
    let mut password_start = None;
    let mut password_length = None;

    for (line_number, line) in input.lines().enumerate() {
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("Malformed parameter on line {}", line_number + 1))?;
        let value = value.trim();
        match key.trim().to_ascii_lowercase().as_str() {
            "seed" if seed.is_none() => seed = Some(value.to_string()),
            "password start" if password_start.is_none() => {
                password_start =
                    Some(value.parse().map_err(|_| {
                        format!("Invalid password start on line {}", line_number + 1)
                    })?);
            }
            "password length" if password_length.is_none() => {
                password_length =
                    Some(value.parse().map_err(|_| {
                        format!("Invalid password length on line {}", line_number + 1)
                    })?);
            }
            _ => {
                return Err(format!(
                    "Unexpected or duplicate parameter on line {}",
                    line_number + 1
                ));
            }
        }
    }

    let seed = seed.ok_or_else(|| "Missing seed".to_string())?;
    if seed.is_empty() {
        return Err("Seed must not be empty".into());
    }
    let password_start = password_start.ok_or_else(|| "Missing password start".to_string())?;
    if password_start == 0 {
        return Err("Password start is one-based and must be positive".into());
    }
    let password_length = password_length.ok_or_else(|| "Missing password length".to_string())?;

    Ok(Parameters {
        seed,
        password_start,
        password_length,
    })
}

fn password(seed: &str, password_start: u128, password_length: usize) -> Result<String, String> {
    if password_start == 0 {
        return Err("Password start is one-based and must be positive".into());
    }
    let start = password_start - 1;
    let letters: Vec<char> = seed.chars().collect();
    let mut result = String::new();
    for offset in 0..password_length {
        let index = start
            .checked_add(offset as u128)
            .ok_or_else(|| "Requested password range is too large".to_string())?;
        result.push(character_at(&letters, index)?);
    }
    Ok(result)
}

fn part1(parameters: &Parameters) {
    let result = password(
        &parameters.seed,
        parameters.password_start,
        parameters.password_length,
    )
    .unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    println!("Day 8, Part 1");
    super::print_answer("The password is", result);
}

fn part2(parameters: &Parameters) {
    let start = parameters
        .password_start
        .checked_add(100_000_000_000_000)
        .unwrap_or_else(|| {
            eprintln!("Password start overflowed");
            std::process::exit(1);
        });
    let result =
        password(&parameters.seed, start, parameters.password_length).unwrap_or_else(|error| {
            eprintln!("{error}");
            std::process::exit(1);
        });
    println!("Day 8, Part 2");
    super::print_answer("The password is", result);
}

pub fn run(part: Option<u8>) {
    let input =
        fs::read_to_string("inputs/day08.txt").expect("Should have been able to read the file");
    let parameters = parse_input(&input).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    match part {
        Some(1) => part1(&parameters),
        Some(2) => part2(&parameters),
        None => {
            part1(&parameters);
            part2(&parameters);
        }
        _ => super::invalid_part(),
    }
}

#[cfg(test)]
mod tests {
    use super::{character_at, parse_input, password};

    #[test]
    fn generates_example_password() {
        assert_eq!(password("abcde", 60, 8).unwrap(), "dceacbed");
    }

    #[test]
    fn generates_example_password_after_large_offset() {
        assert_eq!(
            password("abcde", 100_000_000_000_060, 8).unwrap(),
            "edebcaac"
        );
    }

    #[test]
    fn parses_and_solves_input_parameters() {
        let input = "\
Seed: smqnhbjc
Password start: 1531
Password length: 16
";
        let parameters = parse_input(input).unwrap();
        assert_eq!(
            password(
                &parameters.seed,
                parameters.password_start,
                parameters.password_length
            )
            .unwrap(),
            "nqjbhnscjqmhnqjb"
        );
        assert_eq!(
            password(
                &parameters.seed,
                parameters.password_start + 100_000_000_000_000,
                parameters.password_length
            )
            .unwrap(),
            "scjjqnhmqsjbhmqs"
        );
    }

    #[test]
    fn reads_characters_across_extended_steps() {
        let seed = ['a', 'b', 'c'];

        assert_eq!(character_at(&seed, 2).unwrap(), 'c');
        assert_eq!(character_at(&seed, 3).unwrap(), 'a');
        assert_eq!(character_at(&seed, 8).unwrap(), 'c');
    }

    #[test]
    fn rejects_missing_or_invalid_parameters() {
        assert!(parse_input("Seed: abc\n").is_err());
        assert!(parse_input("Seed: abc\nPassword start: zero\nPassword length: 4\n").is_err());
        assert!(parse_input("Seed: \nPassword start: 1\nPassword length: 4\n").is_err());
    }
}
