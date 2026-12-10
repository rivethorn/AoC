use std::collections::HashMap;
use std::fs;

type Point = (i128, i128);

#[derive(Clone, Copy, Debug)]
enum Rule {
    Absolute {
        target: usize,
        point: Point,
    },
    Relative {
        target: usize,
        from: usize,
        delta: Point,
    },
    Between {
        target: usize,
        a: usize,
        b: usize,
    },
}

#[derive(Debug)]
struct Location {
    name: String,
    point: Option<Point>,
}

fn parse_pair(input: &str) -> Result<Point, String> {
    let (x, y) = input
        .split_once(',')
        .ok_or_else(|| format!("Expected coordinate pair, got {input:?}"))?;
    Ok((
        x.parse()
            .map_err(|_| format!("Invalid x coordinate {x:?}"))?,
        y.parse()
            .map_err(|_| format!("Invalid y coordinate {y:?}"))?,
    ))
}

fn parse_input(input: &str) -> Result<(Vec<Rule>, Vec<Location>), String> {
    let mut rules = Vec::new();
    let mut locations = Vec::<Location>::new();
    let mut indices = HashMap::<String, usize>::new();

    let mut location_id = |name: &str| {
        if let Some(&id) = indices.get(name) {
            id
        } else {
            let id = locations.len();
            let name = name.to_string();
            indices.insert(name.clone(), id);
            locations.push(Location { name, point: None });
            id
        }
    };

    for (line_number, line) in input.lines().enumerate() {
        let words: Vec<_> = line.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        if words.len() < 4 || words[1] != "is" {
            return Err(format!("Malformed instruction on line {}", line_number + 1));
        }

        let target = location_id(words[0]);
        let rule = match words[2] {
            "at" if words.len() == 4 => Rule::Absolute {
                target,
                point: parse_pair(words[3])?,
            },
            "between" if words.len() == 6 && words[4] == "and" => Rule::Between {
                target,
                a: location_id(words[3]),
                b: location_id(words[5]),
            },
            _ if words.len() == 5 && words[3] == "from" => Rule::Relative {
                target,
                from: location_id(words[4]),
                delta: parse_pair(words[2])?,
            },
            _ => return Err(format!("Malformed instruction on line {}", line_number + 1)),
        };
        rules.push(rule);
    }
    Ok((rules, locations))
}

fn assign(locations: &mut [Location], id: usize, point: Point) -> Result<bool, String> {
    match locations[id].point {
        Some(existing) if existing != point => Err(format!(
            "Conflicting coordinates for {}: {existing:?} and {point:?}",
            locations[id].name
        )),
        Some(_) => Ok(false),
        None => {
            locations[id].point = Some(point);
            Ok(true)
        }
    }
}

fn midpoint(a: Point, b: Point) -> Result<Point, String> {
    let x_sum = a.0 + b.0;
    let y_sum = a.1 + b.1;
    if x_sum % 2 != 0 || y_sum % 2 != 0 {
        return Err(format!(
            "Locations {a:?} and {b:?} have no integer midpoint"
        ));
    }
    Ok((x_sum / 2, y_sum / 2))
}

fn resolve(rules: &[Rule], locations: &mut [Location]) -> Result<(), String> {
    loop {
        let mut changed = false;
        for &rule in rules {
            match rule {
                Rule::Absolute { target, point } => {
                    changed |= assign(locations, target, point)?;
                }
                Rule::Relative {
                    target,
                    from,
                    delta,
                } => match (locations[target].point, locations[from].point) {
                    (Some(target_point), Some(from_point)) => {
                        if target_point != (from_point.0 + delta.0, from_point.1 + delta.1) {
                            return Err(format!(
                                "Relative instruction for {} is inconsistent",
                                locations[target].name
                            ));
                        }
                    }
                    (Some(target_point), None) => {
                        changed |= assign(
                            locations,
                            from,
                            (target_point.0 - delta.0, target_point.1 - delta.1),
                        )?;
                    }
                    (None, Some(from_point)) => {
                        changed |= assign(
                            locations,
                            target,
                            (from_point.0 + delta.0, from_point.1 + delta.1),
                        )?;
                    }
                    (None, None) => {}
                },
                Rule::Between { target, a, b } => {
                    match (
                        locations[target].point,
                        locations[a].point,
                        locations[b].point,
                    ) {
                        (Some(target_point), Some(a_point), Some(b_point)) => {
                            if target_point != midpoint(a_point, b_point)? {
                                return Err(format!(
                                    "Between instruction for {} is inconsistent",
                                    locations[target].name
                                ));
                            }
                        }
                        (Some(target_point), Some(a_point), None) => {
                            changed |= assign(
                                locations,
                                b,
                                (
                                    2 * target_point.0 - a_point.0,
                                    2 * target_point.1 - a_point.1,
                                ),
                            )?;
                        }
                        (Some(target_point), None, Some(b_point)) => {
                            changed |= assign(
                                locations,
                                a,
                                (
                                    2 * target_point.0 - b_point.0,
                                    2 * target_point.1 - b_point.1,
                                ),
                            )?;
                        }
                        (None, Some(a_point), Some(b_point)) => {
                            changed |= assign(locations, target, midpoint(a_point, b_point)?)?;
                        }
                        _ => {}
                    }
                }
            }
        }
        if !changed {
            return Ok(());
        }
    }
}

fn solve_linear(rules: &[Rule], locations: &[Location], target: usize) -> Result<Point, String> {
    let mut neighbors = vec![Vec::new(); locations.len()];
    for rule in rules {
        let involved = match *rule {
            Rule::Absolute { target, .. } => vec![target],
            Rule::Relative { target, from, .. } => vec![target, from],
            Rule::Between { target, a, b } => vec![target, a, b],
        };
        for &a in &involved {
            for &b in &involved {
                if a != b && !neighbors[a].contains(&b) {
                    neighbors[a].push(b);
                }
            }
        }
    }

    let mut in_component = vec![false; locations.len()];
    let mut pending = vec![target];
    in_component[target] = true;
    while let Some(location) = pending.pop() {
        for &neighbor in &neighbors[location] {
            if !in_component[neighbor] {
                in_component[neighbor] = true;
                pending.push(neighbor);
            }
        }
    }

    let mut columns = vec![None; locations.len()];
    let mut variable_count = 0;
    for (id, &included) in in_component.iter().enumerate() {
        if included {
            columns[id] = Some(variable_count);
            variable_count += 1;
        }
    }

    let mut matrix = Vec::<Vec<f64>>::new();
    for rule in rules {
        let mut row = vec![0.0; variable_count + 2];
        match *rule {
            Rule::Absolute { target, point } if in_component[target] => {
                row[columns[target].unwrap()] = 1.0;
                row[variable_count] = point.0 as f64;
                row[variable_count + 1] = point.1 as f64;
            }
            Rule::Relative {
                target,
                from,
                delta,
            } if in_component[target] => {
                row[columns[target].unwrap()] += 1.0;
                row[columns[from].unwrap()] -= 1.0;
                row[variable_count] = delta.0 as f64;
                row[variable_count + 1] = delta.1 as f64;
            }
            Rule::Between { target, a, b } if in_component[target] => {
                row[columns[target].unwrap()] += 2.0;
                row[columns[a].unwrap()] -= 1.0;
                row[columns[b].unwrap()] -= 1.0;
            }
            _ => continue,
        }
        matrix.push(row);
    }

    let mut pivot_rows = vec![None; variable_count];
    let mut pivot_row = 0;
    const EPSILON: f64 = 1e-10;
    for column in 0..variable_count {
        let Some(best_row) = (pivot_row..matrix.len())
            .max_by(|&a, &b| matrix[a][column].abs().total_cmp(&matrix[b][column].abs()))
        else {
            break;
        };
        if matrix[best_row][column].abs() < EPSILON {
            continue;
        }
        matrix.swap(pivot_row, best_row);
        let pivot = matrix[pivot_row][column];
        for value in &mut matrix[pivot_row][column..] {
            *value /= pivot;
        }

        for row in 0..matrix.len() {
            if row == pivot_row {
                continue;
            }
            let factor = matrix[row][column];
            if factor.abs() < EPSILON {
                continue;
            }
            for entry in column..variable_count + 2 {
                matrix[row][entry] -= factor * matrix[pivot_row][entry];
            }
        }
        pivot_rows[column] = Some(pivot_row);
        pivot_row += 1;
    }

    for row in &matrix {
        if row[..variable_count]
            .iter()
            .all(|value| value.abs() < EPSILON)
            && (row[variable_count].abs() >= 1e-6 || row[variable_count + 1].abs() >= 1e-6)
        {
            return Err("The location instructions are inconsistent".into());
        }
    }

    let target_column = columns[target].unwrap();
    let row_index = pivot_rows[target_column]
        .ok_or_else(|| format!("Could not uniquely resolve {}", locations[target].name))?;
    let target_row = &matrix[row_index];
    if (0..variable_count)
        .any(|column| pivot_rows[column].is_none() && target_row[column].abs() >= EPSILON)
    {
        return Err(format!(
            "Could not uniquely resolve {}",
            locations[target].name
        ));
    }

    let coordinate = |value: f64| -> Result<i128, String> {
        if !value.is_finite() || (value - value.round()).abs() > 1e-6 {
            return Err("The resolved coordinate is not an integer".into());
        }
        Ok(value.round() as i128)
    };
    Ok((
        coordinate(target_row[variable_count])?,
        coordinate(target_row[variable_count + 1])?,
    ))
}

fn solve(input: &str, name: &str) -> Result<Point, String> {
    let (rules, mut locations) = parse_input(input)?;
    resolve(&rules, &mut locations)?;
    let target = locations
        .iter()
        .position(|location| location.name == name)
        .ok_or_else(|| format!("Could not resolve {name}"))?;
    match locations[target].point {
        Some(point) => Ok(point),
        None => solve_linear(&rules, &locations, target),
    }
}

fn part1(input: &str) {
    println!("Day 7, Part 1");
    let (x, y) = solve(input, "SHOVEL").expect("Failed to resolve SHOVEL");
    super::print_answer("The result is", format!("{x},{y}"));
}

fn part2(input: &str) {
    println!("Day 7, Part 2");
    let (x, y) = solve(input, "X").expect("Failed to resolve X");
    super::print_answer("The result is", format!("{x},{y}"));
}

pub fn run(part: Option<u8>) {
    let input =
        fs::read_to_string("inputs/day07.txt").expect("Should have been able to read the file");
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
    use super::*;

    #[test]
    fn parses_and_resolves_relative_location() {
        let input = "\
A is at 10,20
B is 2,-3 from A
";
        assert_eq!(solve(input, "B").unwrap(), (12, 17));
    }

    #[test]
    fn resolves_midpoint_location() {
        let input = "\
A is at 2,4
B is at 8,12
C is between A and B
";
        assert_eq!(solve(input, "C").unwrap(), (5, 8));
    }

    #[test]
    fn rejects_malformed_instructions() {
        assert!(parse_input("A somewhere 1,2").is_err());
        assert!(parse_input("A is totally at 1,2").is_err());
    }

    #[test]
    fn rejects_conflicting_coordinates() {
        let input = "\
A is at 1,2
A is at 3,4
";
        assert!(solve(input, "A").is_err());
    }
}
