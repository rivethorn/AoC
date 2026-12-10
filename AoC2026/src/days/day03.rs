use std::fs;

fn parse_input() -> Vec<Vec<u8>> {
    fs::read_to_string("inputs/day03.txt")
        .expect("Should have been able to read the file")
        .lines()
        .map(|line| line.as_bytes().to_vec())
        .collect()
}

fn count_part1(grid: &[Vec<u8>]) -> usize {
    let height = grid.len();
    let width = grid.first().expect("Empty grid").len();
    assert!(grid.iter().all(|row| row.len() == width), "Ragged grid");

    let mut total = 0;
    for y in 0..height {
        for x in 0..width {
            if grid[y][x] != b'#' {
                continue;
            }
            let max_side = (width - 1 - x).min(height - 1 - y);
            for side in 1..=max_side {
                if grid[y][x + side] == b'#'
                    && grid[y + side][x] == b'#'
                    && grid[y + side][x + side] == b'#'
                {
                    total += 1;
                }
            }
        }
    }
    total
}

fn count_part2(grid: &[Vec<u8>]) -> usize {
    let height = grid.len() as isize;
    let width = grid.first().expect("Empty grid").len() as isize;
    assert!(
        grid.iter().all(|row| row.len() as isize == width),
        "Ragged grid"
    );

    let mut total = 0;
    for y in 0..height {
        for x in 0..width {
            if grid[y as usize][x as usize] != b'#' {
                continue;
            }
            for dx in 1..width {
                for dy in -(height - 1)..height {
                    let bx = -dy;
                    let by = dx;
                    let points = [
                        (x + dx, y + dy),
                        (x + bx, y + by),
                        (x + dx + bx, y + dy + by),
                    ];
                    if points
                        .iter()
                        .any(|&(px, py)| px < 0 || px >= width || py < 0 || py >= height)
                    {
                        continue;
                    }
                    if points.iter().any(|&(px, py)| py < y || (py == y && px < x)) {
                        continue;
                    }
                    if points
                        .iter()
                        .all(|&(px, py)| grid[py as usize][px as usize] == b'#')
                    {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

fn part1(grid: &[Vec<u8>]) {
    println!("Day 3, Part 1");
    let total = count_part1(grid);
    super::print_answer("There are", format!("{total} squares."));
}

fn part2(grid: &[Vec<u8>]) {
    println!("Day 3, Part 2");
    let total = count_part2(grid);
    super::print_answer("There are", format!("{total} squares."));
}

pub fn run(part: Option<u8>) {
    let grid = parse_input();
    match part {
        Some(1) => part1(&grid),
        Some(2) => part2(&grid),
        None => {
            part1(&grid);
            part2(&grid);
        }
        _ => super::invalid_part(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_axis_aligned_squares() {
        assert_eq!(count_part1(&[b"##".to_vec(), b"##".to_vec()]), 1);
        assert_eq!(
            count_part1(&[b"###".to_vec(), b"###".to_vec(), b"###".to_vec(),]),
            5
        );
    }

    #[test]
    fn counts_rotated_squares() {
        assert_eq!(count_part2(&[b"##".to_vec(), b"##".to_vec()]), 1);
        assert_eq!(count_part2(&[b"..".to_vec(), b"..".to_vec()]), 0);
    }
}
