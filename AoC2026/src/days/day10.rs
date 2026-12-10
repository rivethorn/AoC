use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fs,
};

struct Region {
    cells: Vec<Vec<u8>>,
    robots: Vec<usize>,
    shelters: Vec<usize>,
}

fn parse_region(input: &str) -> Result<Region, String> {
    let cells: Vec<Vec<u8>> = input
        .lines()
        .map(|line| line.trim_end_matches('\r').as_bytes().to_vec())
        .filter(|row| !row.is_empty())
        .collect();
    let width = cells
        .first()
        .ok_or_else(|| "Region is empty".to_string())?
        .len();
    if width == 0 || cells.iter().any(|row| row.len() != width) {
        return Err("Region must be a non-empty rectangle".into());
    }

    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (row, line) in cells.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            match cell {
                b'#' | b'.' => {}
                b'@' => robots.push(row * width + col),
                b'S' => shelters.push(row * width + col),
                _ => return Err(format!("Unexpected region tile {:?}", cell as char)),
            }
        }
    }
    if robots.len() != shelters.len() {
        return Err(format!(
            "Region has {} robots but {} shelters",
            robots.len(),
            shelters.len()
        ));
    }
    if robots.is_empty() {
        return Err("Region has no robots".into());
    }
    Ok(Region {
        cells,
        robots,
        shelters,
    })
}

fn minimum_instructions(region: &Region) -> Result<u128, String> {
    let height = region.cells.len();
    let width = region.cells[0].len();
    let cell_count = height * width;
    let mut distances = Vec::with_capacity(region.robots.len());

    for &start in &region.robots {
        let mut distance = vec![usize::MAX; cell_count];
        let mut queue = VecDeque::new();
        distance[start] = 0;
        queue.push_back(start);

        while let Some(cell) = queue.pop_front() {
            let row = cell / width;
            let col = cell % width;
            let next_steps = [
                (row > 0).then_some(cell.wrapping_sub(width)),
                (col + 1 < width).then_some(cell + 1),
                (row + 1 < height).then_some(cell + width),
                (col > 0).then_some(cell.wrapping_sub(1)),
            ];
            for next in next_steps.into_iter().flatten() {
                if region.cells[next / width][next % width] != b'#' && distance[next] == usize::MAX
                {
                    distance[next] = distance[cell] + 1;
                    queue.push_back(next);
                }
            }
        }
        distances.push(distance);
    }

    let count = region.robots.len();
    let state_count = 1usize
        .checked_shl(count as u32)
        .ok_or_else(|| "Region has too many robots for assignment".to_string())?;
    let mut best = vec![u128::MAX; state_count];
    best[0] = 0;

    for mask in 0..state_count {
        let robot = mask.count_ones() as usize;
        if robot == count || best[mask] == u128::MAX {
            continue;
        }
        for (shelter, &cell) in region.shelters.iter().enumerate() {
            let shelter_bit = 1usize << shelter;
            if mask & shelter_bit != 0 {
                continue;
            }
            let distance = distances[robot][cell];
            if distance == usize::MAX {
                continue;
            }
            let next_mask = mask | shelter_bit;
            best[next_mask] = best[next_mask].min(best[mask] + distance as u128);
        }
    }

    let result = best[state_count - 1];
    if result == u128::MAX {
        Err("No assignment can place all robots in separate shelters".into())
    } else {
        Ok(result)
    }
}

fn broadcast_minimum(region: &Region) -> Result<usize, String> {
    let height = region.cells.len();
    let width = region.cells[0].len();
    let cell_count = height * width;
    let mut nearest_shelter = vec![usize::MAX; cell_count];

    for &shelter in &region.shelters {
        let mut distance = vec![usize::MAX; cell_count];
        let mut queue = VecDeque::new();
        distance[shelter] = 0;
        queue.push_back(shelter);

        while let Some(cell) = queue.pop_front() {
            let row = cell / width;
            let col = cell % width;
            let next_steps = [
                (row > 0).then_some(cell.wrapping_sub(width)),
                (col + 1 < width).then_some(cell + 1),
                (row + 1 < height).then_some(cell + width),
                (col > 0).then_some(cell.wrapping_sub(1)),
            ];
            for next in next_steps.into_iter().flatten() {
                if region.cells[next / width][next % width] != b'#' && distance[next] == usize::MAX
                {
                    distance[next] = distance[cell] + 1;
                    queue.push_back(next);
                }
            }
        }

        for (cell, &shelter_distance) in distance.iter().enumerate() {
            nearest_shelter[cell] = nearest_shelter[cell].min(shelter_distance);
        }
    }

    let mut occupied = vec![usize::MAX; cell_count];
    let mut start = region.robots.clone();
    start.sort_unstable();
    let heuristic = |positions: &[usize]| {
        positions
            .iter()
            .map(|&position| nearest_shelter[position])
            .max()
            .unwrap_or(0)
    };
    let mut best_distance = HashMap::new();
    let mut frontier = BinaryHeap::new();
    best_distance.insert(start.clone(), 0usize);
    frontier.push(Reverse((heuristic(&start), 0usize, start)));

    while let Some(Reverse((_estimate, steps, positions))) = frontier.pop() {
        if best_distance.get(&positions) != Some(&steps) {
            continue;
        }
        if positions
            .iter()
            .all(|&position| region.cells[position / width][position % width] == b'S')
        {
            return Ok(steps);
        }

        occupied.fill(usize::MAX);
        for (robot, &position) in positions.iter().enumerate() {
            occupied[position] = robot;
        }

        for (dr, dc) in [(-1isize, 0isize), (0, 1), (1, 0), (0, -1)] {
            let mut order: Vec<_> = (0..positions.len()).collect();
            order.sort_unstable_by_key(|&robot| {
                let row = positions[robot] / width;
                let col = positions[robot] % width;
                match (dr, dc) {
                    (-1, 0) => row,
                    (0, 1) => usize::MAX - col,
                    (1, 0) => usize::MAX - row,
                    (0, -1) => col,
                    _ => unreachable!(),
                }
            });

            let mut next = positions.clone();
            for robot in order {
                let current = positions[robot];
                let row = (current / width) as isize;
                let col = (current % width) as isize;
                let next_row = row + dr;
                let next_col = col + dc;
                if next_row < 0
                    || next_row >= height as isize
                    || next_col < 0
                    || next_col >= width as isize
                {
                    continue;
                }
                let destination = next_row as usize * width + next_col as usize;
                if region.cells[next_row as usize][next_col as usize] == b'#' {
                    continue;
                }
                let occupant = occupied[destination];
                if occupant != usize::MAX && next[occupant] == positions[occupant] {
                    continue;
                }
                next[robot] = destination;
            }
            next.sort_unstable();
            if next == positions {
                continue;
            }

            let next_steps = steps + 1;
            if best_distance
                .get(&next)
                .is_some_and(|&known| known <= next_steps)
            {
                continue;
            }
            let estimate = next_steps + heuristic(&next);
            best_distance.insert(next.clone(), next_steps);
            frontier.push(Reverse((estimate, next_steps, next)));
        }
    }

    Err("No broadcast instruction sequence reaches shelters for every robot".into())
}

fn solve(input: &str) -> Result<u128, String> {
    let mut product = 1u128;
    let mut region_count = 0;
    for (index, block) in input.split("\n\n").enumerate() {
        if block.trim().is_empty() {
            continue;
        }
        let region =
            parse_region(block).map_err(|error| format!("Region {}: {error}", index + 1))?;
        let minimum = minimum_instructions(&region)
            .map_err(|error| format!("Region {}: {error}", index + 1))?;
        product = product
            .checked_mul(minimum)
            .ok_or_else(|| "Product of region instruction counts overflowed".to_string())?;
        region_count += 1;
    }
    if region_count == 0 {
        return Err("Input contains no regions".into());
    }
    Ok(product)
}

fn solve_broadcast(input: &str) -> Result<u128, String> {
    let mut product = 1u128;
    let mut region_count = 0;
    for (index, block) in input.split("\n\n").enumerate() {
        if block.trim().is_empty() {
            continue;
        }
        let region =
            parse_region(block).map_err(|error| format!("Region {}: {error}", index + 1))?;
        let minimum =
            broadcast_minimum(&region).map_err(|error| format!("Region {}: {error}", index + 1))?;
        product = product
            .checked_mul(minimum as u128)
            .ok_or_else(|| "Product of region instruction counts overflowed".to_string())?;
        region_count += 1;
    }
    if region_count == 0 {
        return Err("Input contains no regions".into());
    }
    Ok(product)
}

fn solve_parts(input: &str, part: Option<u8>) -> Result<Vec<(u8, u128)>, String> {
    match part {
        Some(1) => Ok(vec![(1, solve(input)?)]),
        Some(2) => Ok(vec![(2, solve_broadcast(input)?)]),
        None => Ok(vec![(1, solve(input)?), (2, solve_broadcast(input)?)]),
        Some(other) => Err(format!("Invalid part: {other}")),
    }
}

pub fn run(part: Option<u8>) {
    let input =
        fs::read_to_string("inputs/day10.txt").expect("Should have been able to read the file");
    let answers = solve_parts(&input, part).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    for (part, answer) in answers {
        println!("Day 10, Part {part}");
        super::print_answer("The product of minimum instruction counts is", answer);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        broadcast_minimum, minimum_instructions, parse_region, solve, solve_broadcast, solve_parts,
    };

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn matches_each_example_region_minimum() {
        let regions: Vec<_> = EXAMPLE
            .split("\n\n")
            .map(|block| parse_region(block).unwrap())
            .collect();
        let results: Vec<_> = regions
            .iter()
            .map(|region| minimum_instructions(region).unwrap())
            .collect();
        assert_eq!(results, [28, 36, 48]);
    }

    #[test]
    fn multiplies_example_region_minima() {
        assert_eq!(solve(EXAMPLE).unwrap(), 48_384);
    }

    #[test]
    fn rejects_unreachable_shelter_assignment() {
        let region = parse_region("#####\n#@#S#\n#####\n").unwrap();
        assert!(minimum_instructions(&region).is_err());
    }

    #[test]
    fn finds_broadcast_minimum_for_each_example_region() {
        let regions: Vec<_> = EXAMPLE
            .split("\n\n")
            .map(|block| parse_region(block).unwrap())
            .collect();
        let results: Vec<_> = regions
            .iter()
            .map(|region| broadcast_minimum(region).unwrap())
            .collect();
        assert_eq!(results, [21, 16, 34]);
    }

    #[test]
    fn multiplies_broadcast_example_minima() {
        assert_eq!(solve_broadcast(EXAMPLE).unwrap(), 11_424);
    }

    #[test]
    fn default_runs_both_parts() {
        assert_eq!(
            solve_parts(EXAMPLE, None).unwrap(),
            [(1, 48_384), (2, 11_424)]
        );
        assert_eq!(solve_parts(EXAMPLE, Some(1)).unwrap(), [(1, 48_384)]);
        assert_eq!(solve_parts(EXAMPLE, Some(2)).unwrap(), [(2, 11_424)]);
    }
}
