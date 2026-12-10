use std::collections::VecDeque;
use std::fs;

type Graph = (Vec<Vec<usize>>, Vec<usize>);
type GridPositions = Vec<(isize, isize)>;
type GridReconstruction = (GridPositions, usize, usize);

fn parse_input() -> Result<Graph, String> {
    let input = fs::read_to_string("inputs/day06.txt")
        .map_err(|error| format!("Could not read day 6 input: {error}"))?;
    let mut edges = Vec::new();
    let mut max_id = 0usize;

    for (line_number, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (source, neighbors) = line
            .split_once('-')
            .ok_or_else(|| format!("Malformed graph entry on line {}", line_number + 1))?;
        let source: usize = source
            .parse()
            .map_err(|_| format!("Invalid node ID on line {}", line_number + 1))?;
        max_id = max_id.max(source);
        for neighbor in neighbors.split(',') {
            let target: usize = neighbor
                .parse()
                .map_err(|_| format!("Invalid neighbor on line {}", line_number + 1))?;
            max_id = max_id.max(target);
            edges.push((source, target));
        }
    }

    let mut adjacency = vec![Vec::new(); max_id + 1];
    for (source, target) in edges {
        if source == target {
            return Err("Self-edges are not allowed".into());
        }
        if adjacency[source].contains(&target) {
            continue;
        }
        if adjacency[source].len() >= 4 || adjacency[target].len() >= 4 {
            return Err("A light has more than four connections".into());
        }
        adjacency[source].push(target);
        adjacency[target].push(source);
    }
    let degree = adjacency.iter().map(Vec::len).collect();
    Ok((adjacency, degree))
}

fn bfs(start: usize, adjacency: &[Vec<usize>]) -> Vec<Option<usize>> {
    let mut distance = vec![None; adjacency.len()];
    let mut queue = VecDeque::from([start]);
    distance[start] = Some(0);

    while let Some(current) = queue.pop_front() {
        for &neighbor in &adjacency[current] {
            if distance[neighbor].is_none() {
                distance[neighbor] = Some(distance[current].unwrap() + 1);
                queue.push_back(neighbor);
            }
        }
    }
    distance
}

fn find_corners(degree: &[usize]) -> Result<[usize; 4], String> {
    let corners: Vec<_> = degree
        .iter()
        .enumerate()
        .filter_map(|(id, &value)| (value == 2).then_some(id))
        .collect();
    corners
        .try_into()
        .map_err(|corners: Vec<usize>| format!("Expected four corners, found {}", corners.len()))
}

fn part1(adjacency: &[Vec<usize>], degree: &[usize]) -> Result<(), String> {
    println!("Day 6, Part 1");
    let corners = find_corners(degree)?;
    let mut farthest = vec![0; degree.len()];

    for corner in corners {
        let distances = bfs(corner, adjacency);
        for id in 0..degree.len() {
            if degree[id] == 0 {
                continue;
            }
            let distance = distances[id].ok_or_else(|| "The graph is disconnected".to_string())?;
            farthest[id] = farthest[id].max(distance);
        }
    }

    let best = (0..degree.len())
        .filter(|&id| degree[id] > 0)
        .map(|id| farthest[id])
        .min()
        .ok_or_else(|| "The graph has no lights".to_string())?;
    let centers: Vec<_> = (0..degree.len())
        .filter(|&id| degree[id] > 0 && farthest[id] == best)
        .collect();
    if centers.len() != 1 {
        return Err(format!("Expected one center, found {}", centers.len()));
    }
    super::print_answer("Center light ID", centers[0]);
    Ok(())
}

fn reconstruct_grid(
    adjacency: &[Vec<usize>],
    degree: &[usize],
) -> Result<GridReconstruction, String> {
    let corners = find_corners(degree)?;
    let origin = corners[0];
    let d_origin = bfs(origin, adjacency);

    let max_corner_distance = corners
        .iter()
        .filter(|&&corner| corner != origin)
        .filter_map(|&corner| d_origin[corner])
        .max()
        .ok_or_else(|| "Could not determine opposite corner".to_string())?;
    let opposites: Vec<_> = corners
        .iter()
        .copied()
        .filter(|&corner| corner != origin && d_origin[corner] == Some(max_corner_distance))
        .collect();
    if opposites.len() != 1 {
        return Err("Could not uniquely determine opposite corner".into());
    }
    let opposite = opposites[0];
    let other_corners: Vec<_> = corners
        .iter()
        .copied()
        .filter(|&corner| corner != origin && corner != opposite)
        .collect();
    let (corner_u, corner_v) = (other_corners[0], other_corners[1]);
    let width = d_origin[corner_u].unwrap() + 1;
    let height = d_origin[corner_v].unwrap() + 1;
    if width < 2 || height < 2 || d_origin[opposite] != Some(width + height - 2) {
        return Err("Corner distances do not describe a rectangle".into());
    }

    let d_u = bfs(corner_u, adjacency);
    let d_v = bfs(corner_v, adjacency);
    let mut positions = vec![(-1isize, -1isize); degree.len()];
    let mut cells = vec![None; width * height];
    let mut light_count = 0;

    for id in 0..degree.len() {
        if degree[id] == 0 {
            continue;
        }
        let (Some(d0), Some(du), Some(dv)) = (d_origin[id], d_u[id], d_v[id]) else {
            return Err("The graph is disconnected".into());
        };
        let u_numerator = d0 as isize - du as isize + width as isize - 1;
        let v_numerator = d0 as isize - dv as isize + height as isize - 1;
        if u_numerator % 2 != 0 || v_numerator % 2 != 0 {
            return Err("Could not assign a light to an integer grid position".into());
        }
        let (u, v) = (u_numerator / 2, v_numerator / 2);
        if u < 0 || u >= width as isize || v < 0 || v >= height as isize {
            return Err("A light falls outside the reconstructed grid".into());
        }
        if d0 != u as usize + v as usize
            || du != (width - 1 - u as usize) + v as usize
            || dv != u as usize + (height - 1 - v as usize)
        {
            return Err("Graph distances do not describe a rectangular grid".into());
        }
        let cell = v as usize * width + u as usize;
        if cells[cell].replace(id).is_some() {
            return Err("Multiple lights map to the same grid position".into());
        }
        positions[id] = (u, v);
        light_count += 1;
    }

    if light_count != width * height || cells.iter().any(Option::is_none) {
        return Err("The graph does not fill a complete rectangular grid".into());
    }
    for id in 0..degree.len() {
        for &neighbor in &adjacency[id] {
            let (x1, y1) = positions[id];
            let (x2, y2) = positions[neighbor];
            if (x1 - x2).abs() + (y1 - y2).abs() != 1 {
                return Err("A graph edge is not between adjacent grid lights".into());
            }
        }
    }
    Ok((positions, width, height))
}

fn part2(adjacency: &[Vec<usize>], degree: &[usize]) -> Result<(), String> {
    println!("Day 6, Part 2");
    const TARGET_ID: usize = 2026;
    const ANCHORS: [(usize, (isize, isize)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    if [TARGET_ID, 1, 2, 3]
        .iter()
        .any(|&id| id >= degree.len() || degree[id] == 0)
    {
        return Err("One or more required light IDs do not exist".into());
    }

    let (positions, width, height) = reconstruct_grid(adjacency, degree)?;
    println!("Reconstructed grid: {width} x {height}");

    let directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut matches = Vec::new();
    for &(ex, ey) in &directions {
        for &(fx, fy) in &directions {
            if ex * fx + ey * fy != 0 {
                continue;
            }
            let (au, av) = positions[ANCHORS[0].0];
            let offset = (
                ANCHORS[0].1.0 - ex * au - fx * av,
                ANCHORS[0].1.1 - ey * au - fy * av,
            );
            let consistent = ANCHORS.iter().all(|&(id, (x, y))| {
                let (u, v) = positions[id];
                (ex * u + fx * v + offset.0, ey * u + fy * v + offset.1) == (x, y)
            });
            if consistent {
                let (u, v) = positions[TARGET_ID];
                matches.push((ex * u + fx * v + offset.0, ey * u + fy * v + offset.1));
            }
        }
    }
    match matches.as_slice() {
        [(x, y)] => super::print_answer(
            &format!("Light {TARGET_ID} coordinates"),
            format!("({x}, {y})"),
        ),
        [] => return Err("No grid orientation matches the known coordinates".into()),
        _ => {
            return Err(format!(
                "Grid orientation is ambiguous: {} transforms match",
                matches.len()
            ));
        }
    }
    Ok(())
}

pub fn run(part: Option<u8>) {
    let (adjacency, degree) = parse_input().unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let result = match part {
        Some(1) => part1(&adjacency, &degree),
        Some(2) => part2(&adjacency, &degree),
        None => part1(&adjacency, &degree).and_then(|_| part2(&adjacency, &degree)),
        _ => super::invalid_part(),
    };
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square_three_by_three() -> (Vec<Vec<usize>>, Vec<usize>) {
        let mut adjacency = vec![Vec::new(); 9];
        for y in 0..3 {
            for x in 0..3 {
                let id = y * 3 + x;
                if x + 1 < 3 {
                    let right = id + 1;
                    adjacency[id].push(right);
                    adjacency[right].push(id);
                }
                if y + 1 < 3 {
                    let down = id + 3;
                    adjacency[id].push(down);
                    adjacency[down].push(id);
                }
            }
        }
        let degree = adjacency.iter().map(Vec::len).collect();
        (adjacency, degree)
    }

    #[test]
    fn finds_center_light_of_grid() {
        let (adjacency, degree) = square_three_by_three();

        assert_eq!(part1(&adjacency, &degree).unwrap(), ());
    }

    #[test]
    fn reconstructs_complete_grid() {
        let (adjacency, degree) = square_three_by_three();
        let (positions, width, height) = reconstruct_grid(&adjacency, &degree).unwrap();

        assert_eq!((width, height), (3, 3));
        assert_eq!(positions[0], (0, 0));
        assert_eq!(positions[8], (2, 2));
    }

    #[test]
    fn rejects_wrong_corner_count() {
        assert_eq!(
            find_corners(&[2, 3, 2]).unwrap_err(),
            "Expected four corners, found 2"
        );
    }
}
