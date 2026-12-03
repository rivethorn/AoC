package aoc26

import "core:fmt"
import "core:os"
import "core:sort"
import "core:strconv"
import "core:strings"
import "core:terminal/ansi"

@(private = "file")
parse_input :: proc() -> (input: []string, err: os.Error) {
	f := os.read_entire_file("inputs/day01.txt", context.temp_allocator) or_return
	input = strings.split(strings.trim_space(string(f)), "\n", context.temp_allocator)

	return input, os.General_Error.None
}

@(private = "file")
Entry :: struct {
	number, freq: int,
}

@(private = "file")
find_occurrences :: proc() -> (occ: []Entry, err: os.Error) {
	lines := parse_input() or_return

	board := make(map[int]int, context.temp_allocator)
	defer delete(board)

	for line in lines {
		line := strconv.parse_int(line) or_break

		if line in board {
			board[line] += 1
		} else {
			board[line] = 1
		}
	}

	occurrances := make([dynamic]Entry, context.temp_allocator)
	defer delete(occurrances)

	for num, freq in board {
		append(&occurrances, Entry{num, freq})
	}

	sort.quick_sort_proc(occurrances[:], proc(a, b: Entry) -> int {
		switch {
		case a.freq > b.freq:
			return 1
		case a.freq < b.freq:
			return -1
		case:
			return 0
		}
	})

	return occurrances[:], os.General_Error.None
}

@(private = "file")
part1 :: proc(occs: []Entry) -> os.Error {
	fmt.println("Day 1, Part 1")

	top_three := occs[len(occs) - 3:]

	result := 1
	for en in top_three {
		result *= en.number
	}

	fmt.printfln("The result is %s%i", ansi.sgr(ansi.BOLD), result)

	return os.General_Error.None
}

@(private = "file")
part2 :: proc(occs: []Entry) -> os.Error {
	fmt.println("Day 1, Part 2")

	last_three := occs[:3]

	result := 1
	for en in last_three {
		result *= en.number
	}

	fmt.printfln("The result is %s%i", ansi.sgr(ansi.BOLD), result)

	return os.General_Error.None
}

day01_run :: proc(part: int) -> os.Error {
	occs := find_occurrences() or_return

	switch part {
	case 1:
		part1(occs) or_return
	case 2:
		part2(occs) or_return
	case:
		part1(occs) or_return
		part2(occs) or_return
	}

	return os.General_Error.None
}
