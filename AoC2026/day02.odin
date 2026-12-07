package aoc26

import "core:fmt"
import "core:os"
import "core:strings"
import "core:terminal/ansi"

@(private = "file")
WAYPOINTS :: [?]rune{'r', 'o', 'y', 'g', 'b', 'v'}

@(private = "file")
parse_input :: proc() -> (input: string, err: os.Error) {
	f := os.read_entire_file("inputs/day02.txt", context.temp_allocator) or_return
	input = strings.trim_space(string(f))
	return
}

@(private = "file")
waypoint_index :: proc(color: rune) -> int {
	switch color {
	case 'r':
		return 0
	case 'o':
		return 1
	case 'y':
		return 2
	case 'g':
		return 3
	case 'b':
		return 4
	case 'v':
		return 5
	}
	return -1
}

@(private = "file")
waypoint_distance :: proc(current, target: int) -> int {
	distance := (target - current + len(WAYPOINTS)) % len(WAYPOINTS)
	if distance == 0 {
		return len(WAYPOINTS)
	}
	return distance
}

@(private = "file")
part1 :: proc(input: string) {
	fmt.println("Day 2, Part 1")

	current := 0
	total_distance := 0

	for move in input {
		target := waypoint_index(move)
		assert(target >= 0)

		distance := waypoint_distance(current, target)
		total_distance += distance
		current = target
	}

	fmt.printfln("The total distance is %s%i", ansi.sgr(ansi.BOLD), total_distance)
}

@(private = "file")
part2 :: proc(input: string) {
	fmt.println("Day 2, Part 2")

	counts: [len(WAYPOINTS)]int
	instruction_count := 0

	for move in input {
		target := waypoint_index(move)
		assert(target >= 0)

		counts[target] += 1
		instruction_count += 1
	}

	current := 0
	total_distance := 0

	for _ in 0 ..< instruction_count {
		best_idx := -1
		best_distance := 0

		for _, idx in WAYPOINTS {
			if counts[idx] == 0 {
				continue
			}

			distance := waypoint_distance(current, idx)

			if distance > best_distance {
				best_distance = distance
				best_idx = idx
			}
		}

		assert(best_idx >= 0)

		counts[best_idx] -= 1
		current = best_idx
		total_distance += best_distance
	}

	fmt.printfln("The total distance is %s%i", ansi.sgr(ansi.BOLD), total_distance)
}

day02_run :: proc(part: int) -> os.Error {
	input := parse_input() or_return

	switch part {
	case 1:
		part1(input)
	case 2:
		part2(input)
	case:
		part1(input)
		part2(input)
	}

	return os.General_Error.None
}
