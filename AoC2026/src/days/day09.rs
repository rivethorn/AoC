use std::{collections::VecDeque, fs};

const NORTH: u8 = 1;
const EAST: u8 = 2;
const SOUTH: u8 = 4;
const WEST: u8 = 8;
const DIRECTIONS: [(isize, isize, u8, u8); 4] = [
    (-1, 0, NORTH, SOUTH),
    (0, 1, EAST, WEST),
    (1, 0, SOUTH, NORTH),
    (0, -1, WEST, EAST),
];
const SHAPES: [(u8, u128); 6] = [
    (NORTH | SOUTH, 2),
    (EAST | WEST, 3),
    (SOUTH | EAST, 5),
    (SOUTH | WEST, 7),
    (NORTH | EAST, 11),
    (NORTH | WEST, 13),
];
const ALL_SHAPES: u8 = (1 << SHAPES.len()) - 1;
const NORTH_SHAPES: u8 = (1 << 0) | (1 << 4) | (1 << 5);
const EAST_SHAPES: u8 = (1 << 1) | (1 << 2) | (1 << 4);
const SOUTH_SHAPES: u8 = (1 << 0) | (1 << 2) | (1 << 3);
const WEST_SHAPES: u8 = (1 << 1) | (1 << 3) | (1 << 5);

type Board = Vec<Vec<u8>>;

fn shape_domain(tile: u8) -> u8 {
    if tile == b'.' {
        ALL_SHAPES
    } else {
        let mask = shape_mask(tile).expect("Known trace was validated");
        1 << SHAPES
            .iter()
            .position(|&(candidate, _)| candidate == mask)
            .unwrap()
    }
}

fn domain_contains(domain: u8, shape_index: usize) -> bool {
    domain & (1 << shape_index) != 0
}

fn domain_connects(domain: u8, direction: u8) -> bool {
    domain & direction_shapes(direction) != 0
}

fn domain_len(domain: u8) -> u32 {
    domain.count_ones()
}

fn domain_always_connects(domain: u8, direction: u8) -> bool {
    domain != 0 && domain & direction_shapes(direction) == domain
}

fn direction_shapes(direction: u8) -> u8 {
    match direction {
        NORTH => NORTH_SHAPES,
        EAST => EAST_SHAPES,
        SOUTH => SOUTH_SHAPES,
        WEST => WEST_SHAPES,
        _ => unreachable!("Invalid trace direction"),
    }
}

fn neighboring_cell(index: usize, direction: usize, height: usize, width: usize) -> Option<usize> {
    let row = index / width;
    let col = index % width;
    match direction {
        0 if row > 0 => Some(index - width),
        1 if col + 1 < width => Some(index + 1),
        2 if row + 1 < height => Some(index + width),
        3 if col > 0 => Some(index - 1),
        _ => None,
    }
}

fn shape_mask(tile: u8) -> Option<u8> {
    SHAPES
        .iter()
        .find_map(|&(mask, _)| (shape_char(mask) == tile).then_some(mask))
}

fn shape_char(mask: u8) -> u8 {
    if mask == (NORTH | SOUTH) {
        b'|'
    } else if mask == (EAST | WEST) {
        b'-'
    } else if mask == (SOUTH | EAST) {
        b'F'
    } else if mask == (SOUTH | WEST) {
        b'7'
    } else if mask == (NORTH | EAST) {
        b'L'
    } else if mask == (NORTH | WEST) {
        b'J'
    } else {
        unreachable!("Invalid trace shape")
    }
}

fn parse_input(input: &str) -> Result<Board, String> {
    let board: Board = input
        .lines()
        .map(|line| line.trim_end_matches('\r').as_bytes().to_vec())
        .filter(|row| !row.is_empty())
        .collect();
    let width = board
        .first()
        .ok_or_else(|| "The board is empty".to_string())?
        .len();
    if width == 0 || board.iter().any(|row| row.len() != width) {
        return Err("The board must be a non-empty rectangle".into());
    }
    if let Some(tile) = board
        .iter()
        .flatten()
        .find(|&&tile| tile != b'#' && tile != b'.' && shape_mask(tile).is_none())
    {
        return Err(format!("Unexpected board tile {:?}", *tile as char));
    }
    Ok(board)
}

fn repair(board: &Board) -> Result<Vec<Vec<Vec<u8>>>, String> {
    let height = board.len();
    let width = board[0].len();
    let mut domains = vec![vec![Vec::new(); width]; height];

    for row in 0..height {
        for col in 0..width {
            let tile = board[row][col];
            if tile == b'#' {
                continue;
            }
            domains[row][col] = if tile == b'.' {
                SHAPES.iter().map(|&(mask, _)| mask).collect()
            } else {
                vec![shape_mask(tile).expect("Known trace was validated")]
            };
        }
    }

    loop {
        let mut changed = false;
        for row in 0..height {
            for col in 0..width {
                if board[row][col] == b'#' {
                    continue;
                }

                let mut retained = Vec::new();
                'candidate: for &candidate in &domains[row][col] {
                    for &(dr, dc, direction, opposite) in &DIRECTIONS {
                        let connects = candidate & direction != 0;
                        let nr = row as isize + dr;
                        let nc = col as isize + dc;
                        let inside =
                            nr >= 0 && nr < height as isize && nc >= 0 && nc < width as isize;
                        if !inside {
                            if connects {
                                continue 'candidate;
                            }
                            continue;
                        }
                        let neighbor_row = nr as usize;
                        let neighbor_col = nc as usize;
                        if board[neighbor_row][neighbor_col] == b'#' {
                            if connects {
                                continue 'candidate;
                            }
                        } else if !domains[neighbor_row][neighbor_col]
                            .iter()
                            .any(|&neighbor| (neighbor & opposite != 0) == connects)
                        {
                            continue 'candidate;
                        }
                    }
                    retained.push(candidate);
                }

                if retained.is_empty() {
                    return Err(format!("No valid trace shape at row {row}, column {col}"));
                }
                if retained.len() != domains[row][col].len() {
                    domains[row][col] = retained;
                    changed = true;
                }
            }
        }
        if !changed {
            return Ok(domains);
        }
    }
}

fn print_time(board: &Board) -> Result<u128, String> {
    let domains = repair(board)?;
    let mut total = 0u128;
    for row in 0..board.len() {
        for col in 0..board[row].len() {
            if board[row][col] == b'#' || domains[row][col].len() != 1 {
                continue;
            }
            let mask = domains[row][col][0];
            let base_time = SHAPES
                .iter()
                .find_map(|&(shape, time)| (shape == mask).then_some(time))
                .expect("Trace mask has a base print time");
            let position_factor = 1 + row as u128 + 1000 * col as u128;
            total += base_time * position_factor;
        }
    }
    Ok(total)
}

fn check_connectivity(domains: &[u8], neighbors: &[[usize; 4]]) -> bool {
    let cell_count = domains.len();
    let active_count = domains.iter().filter(|&&domain| domain != 0).count();
    let mut visited = vec![false; cell_count];
    let Some(start) = domains.iter().position(|&domain| domain != 0) else {
        return false;
    };
    let mut pending = Vec::new();
    pending.push(start);
    visited[start] = true;
    while let Some(cell) = pending.pop() {
        for (direction, &neighbor) in neighbors[cell].iter().enumerate() {
            if neighbor == usize::MAX || domains[neighbor] == 0 || visited[neighbor] {
                continue;
            }
            if domain_connects(domains[cell], DIRECTIONS[direction].2)
                && domain_connects(domains[neighbor], DIRECTIONS[direction].3)
            {
                visited[neighbor] = true;
                pending.push(neighbor);
            }
        }
    }
    if domains
        .iter()
        .enumerate()
        .any(|(cell, &domain)| domain != 0 && !visited[cell])
    {
        return false;
    }

    visited.fill(false);
    pending.clear();
    for start in 0..cell_count {
        if domains[start] == 0 || visited[start] {
            continue;
        }
        let forced_degree = neighbors[start]
            .iter()
            .enumerate()
            .filter(|(direction, neighbor)| {
                let neighbor = **neighbor;
                neighbor != usize::MAX
                    && domains[neighbor] != 0
                    && domain_always_connects(domains[start], DIRECTIONS[*direction].2)
                    && domain_always_connects(domains[neighbor], DIRECTIONS[*direction].3)
            })
            .count();
        if forced_degree == 0 {
            visited[start] = true;
            continue;
        }

        let mut component_size = 0;
        let mut is_closed = true;
        pending.push(start);
        visited[start] = true;
        while let Some(cell) = pending.pop() {
            component_size += 1;
            let mut forced_degree = 0;
            for (direction, &neighbor) in neighbors[cell].iter().enumerate() {
                if neighbor == usize::MAX || domains[neighbor] == 0 {
                    continue;
                }
                if domain_always_connects(domains[cell], DIRECTIONS[direction].2)
                    && domain_always_connects(domains[neighbor], DIRECTIONS[direction].3)
                {
                    forced_degree += 1;
                    if !visited[neighbor] {
                        visited[neighbor] = true;
                        pending.push(neighbor);
                    }
                }
            }
            if forced_degree != 2 {
                is_closed = false;
            }
        }
        if is_closed && component_size < active_count {
            return false;
        }
    }
    true
}

fn propagate_circuit(
    domains: &mut [u8],
    seeds: &[usize],
    neighbors: &[[usize; 4]],
    trail: &mut Vec<(usize, u8)>,
) -> bool {
    let mut pending = VecDeque::with_capacity(seeds.len() + 16);
    let mut queued = vec![false; domains.len()];
    for &seed in seeds {
        if !queued[seed] {
            pending.push_back(seed);
            queued[seed] = true;
        }
    }

    while let Some(cell) = pending.pop_front() {
        queued[cell] = false;
        if domains[cell] == 0 {
            continue;
        }
        let mut retained = 0u8;
        'candidate: for (shape, &(mask, _)) in SHAPES.iter().enumerate() {
            if !domain_contains(domains[cell], shape) {
                continue;
            }
            for (direction, &(_, _, edge, opposite)) in DIRECTIONS.iter().enumerate() {
                let connects = mask & edge != 0;
                let neighbor = neighbors[cell][direction];
                if neighbor == usize::MAX {
                    if connects {
                        continue 'candidate;
                    }
                    continue;
                }
                if domains[neighbor] == 0 {
                    if connects {
                        continue 'candidate;
                    }
                } else {
                    let connected_shapes = direction_shapes(opposite);
                    let compatible_shapes = if connects {
                        connected_shapes
                    } else {
                        ALL_SHAPES & !connected_shapes
                    };
                    if domains[neighbor] & compatible_shapes == 0 {
                        continue 'candidate;
                    }
                }
            }
            retained |= 1 << shape;
        }
        if retained == 0 {
            return false;
        }
        if retained != domains[cell] {
            trail.push((cell, domains[cell]));
            domains[cell] = retained;
            for &neighbor in &neighbors[cell] {
                if neighbor != usize::MAX && !queued[neighbor] {
                    pending.push_back(neighbor);
                    queued[neighbor] = true;
                }
            }
        }
    }
    check_connectivity(domains, neighbors)
}

fn solve_circuit(board: &Board) -> Result<Board, String> {
    fn rollback(domains: &mut [u8], trail: &mut Vec<(usize, u8)>, mark: usize) {
        while trail.len() > mark {
            let (cell, domain) = trail.pop().unwrap();
            domains[cell] = domain;
        }
    }

    fn search(
        domains: &mut [u8],
        seeds: &[usize],
        neighbors: &[[usize; 4]],
        trail: &mut Vec<(usize, u8)>,
    ) -> Option<Vec<u8>> {
        let entry_mark = trail.len();
        if !propagate_circuit(domains, seeds, neighbors, trail) {
            rollback(domains, trail, entry_mark);
            return None;
        }

        let branch_cell = (0..domains.len())
            .filter(|&cell| domain_len(domains[cell]) > 1)
            .min_by_key(|&cell| domain_len(domains[cell]));

        let Some(cell) = branch_cell else {
            return Some(domains.to_vec());
        };
        let branch_mark = trail.len();
        let mut candidates = domains[cell];
        while candidates != 0 {
            let candidate = 1u8 << candidates.trailing_zeros();
            candidates &= !candidate;
            trail.push((cell, domains[cell]));
            domains[cell] = candidate;
            let mut branch_seeds = [usize::MAX; DIRECTIONS.len() + 1];
            branch_seeds[0] = cell;
            let mut seed_count = 1;
            for &neighbor in &neighbors[cell] {
                if neighbor != usize::MAX {
                    branch_seeds[seed_count] = neighbor;
                    seed_count += 1;
                }
            }
            if let Some(solution) = search(domains, &branch_seeds[..seed_count], neighbors, trail) {
                return Some(solution);
            }
            rollback(domains, trail, branch_mark);
        }
        rollback(domains, trail, entry_mark);
        None
    }

    let height = board.len();
    let width = board[0].len();
    let domains: Vec<u8> = board
        .iter()
        .flatten()
        .map(|&tile| if tile == b'#' { 0 } else { shape_domain(tile) })
        .collect();
    let mut neighbors = vec![[usize::MAX; 4]; domains.len()];
    for (cell, adjacent) in neighbors.iter_mut().enumerate() {
        for (direction, neighbor) in adjacent.iter_mut().enumerate() {
            *neighbor = neighboring_cell(cell, direction, height, width).unwrap_or(usize::MAX);
        }
    }
    let seeds: Vec<usize> = (0..domains.len()).collect();
    let mut domains = domains;
    let mut trail = Vec::new();
    let solution = search(&mut domains, &seeds, &neighbors, &mut trail)
        .ok_or_else(|| "No single closed circuit satisfies the board".to_string())?;
    Ok(solution
        .chunks(width)
        .zip(board.iter())
        .take(height)
        .map(|(domains, original)| {
            domains
                .iter()
                .zip(original)
                .map(|(&domain, &tile)| {
                    if tile == b'#' {
                        b'#'
                    } else {
                        SHAPES[domain.trailing_zeros() as usize].0
                    }
                })
                .map(shape_char_for_tile)
                .collect()
        })
        .collect())
}

fn shape_char_for_tile(mask: u8) -> u8 {
    if mask == b'#' { b'#' } else { shape_char(mask) }
}

fn full_print_time(board: &Board) -> Result<u128, String> {
    let repaired = solve_circuit(board)?;
    let mut total = 0u128;
    for row in 0..repaired.len() {
        for col in 0..repaired[row].len() {
            if board[row][col] == b'#' {
                continue;
            }
            let mask = shape_mask(repaired[row][col]).expect("Solved tile is a trace");
            let base_time = SHAPES
                .iter()
                .find_map(|&(shape, time)| (shape == mask).then_some(time))
                .expect("Trace mask has a base print time");
            total += base_time * (1 + row as u128 + 1000 * col as u128);
        }
    }
    Ok(total)
}

pub fn run(part: Option<u8>) {
    let input =
        fs::read_to_string("inputs/day09.txt").expect("Should have been able to read the file");
    let board = parse_input(&input).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let results = match part {
        Some(1) => vec![(1, print_time(&board))],
        Some(2) => vec![(2, full_print_time(&board))],
        None => vec![(1, print_time(&board)), (2, full_print_time(&board))],
        _ => super::invalid_part(),
    };
    for (part, result) in results {
        let total = result.unwrap_or_else(|error| {
            eprintln!("{error}");
            std::process::exit(1);
        });
        println!("Day 9, Part {part}");
        super::print_answer("The print time is", format!("{total} microseconds"));
    }
}

#[cfg(test)]
mod tests {
    use super::{full_print_time, parse_input, print_time, repair};

    #[test]
    fn repairs_small_example() {
        let input = "\
...#..
......
F...F.
L..7..
......
...#..
";
        assert_eq!(print_time(&parse_input(input).unwrap()).unwrap(), 290_521);
    }

    #[test]
    fn counts_known_traces_on_tiny_board() {
        let input = "\
F-7
|#|
L-J
";
        assert_eq!(print_time(&parse_input(input).unwrap()).unwrap(), 50_104);
    }

    #[test]
    fn repairs_larger_example() {
        let input = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
        assert_eq!(print_time(&parse_input(input).unwrap()).unwrap(), 1_853_455);
    }

    #[test]
    fn completes_single_circuit_in_small_example() {
        let input = "\
...#..
......
F...F.
L..7..
......
...#..
";
        assert_eq!(
            full_print_time(&parse_input(input).unwrap()).unwrap(),
            662_985
        );
    }

    #[test]
    fn completes_single_circuit_in_larger_example() {
        let input = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
        assert_eq!(
            full_print_time(&parse_input(input).unwrap()).unwrap(),
            2_663_193
        );
    }

    #[test]
    fn rejects_inconsistent_trace_connections() {
        let board = parse_input("F#").unwrap();
        assert!(repair(&board).is_err());
    }
}
