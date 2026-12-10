use std::fs;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn parse_input() -> Vec<usize> {
    fs::read_to_string("inputs/day02.txt")
        .expect("Should have been able to read the file")
        .trim()
        .chars()
        .map(|color| {
            WAYPOINTS
                .iter()
                .position(|&waypoint| waypoint == color)
                .expect("Invalid waypoint color")
        })
        .collect()
}

fn waypoint_distance(current: usize, target: usize) -> usize {
    let distance = (target + WAYPOINTS.len() - current) % WAYPOINTS.len();
    if distance == 0 {
        WAYPOINTS.len()
    } else {
        distance
    }
}

fn part1_result(moves: &[usize]) -> usize {
    let mut current = 0;
    let mut total_distance = 0;
    for &target in moves {
        total_distance += waypoint_distance(current, target);
        current = target;
    }
    total_distance
}

fn part2_result(moves: &[usize]) -> usize {
    let mut counts = [0usize; WAYPOINTS.len()];
    for &target in moves {
        counts[target] += 1;
    }

    let mut current = 0;
    let mut total_distance = 0;
    for _ in 0..moves.len() {
        let target = (0..WAYPOINTS.len())
            .filter(|&idx| counts[idx] > 0)
            .max_by_key(|&idx| (waypoint_distance(current, idx), usize::MAX - idx))
            .expect("No remaining waypoint");
        counts[target] -= 1;
        total_distance += waypoint_distance(current, target);
        current = target;
    }
    total_distance
}

fn part1(moves: &[usize]) {
    println!("Day 2, Part 1");
    let total_distance = part1_result(moves);
    super::print_answer("The total distance is", total_distance);
}

fn part2(moves: &[usize]) {
    println!("Day 2, Part 2");
    let total_distance = part2_result(moves);
    super::print_answer("The total distance is", total_distance);
}

pub fn run(part: Option<u8>) {
    let moves = parse_input();
    match part {
        Some(1) => part1(&moves),
        Some(2) => part2(&moves),
        None => {
            part1(&moves);
            part2(&moves);
        }
        _ => super::invalid_part(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_direct_route_distance() {
        assert_eq!(part1_result(&[2, 4, 5]), 5);
    }

    #[test]
    fn wraps_waypoint_distance() {
        assert_eq!(waypoint_distance(5, 0), 1);
        assert_eq!(waypoint_distance(2, 2), 6);
    }

    #[test]
    fn arranges_repeated_waypoints_by_farthest_option() {
        assert_eq!(part2_result(&[0, 2, 2, 5]), 20);
    }
}
