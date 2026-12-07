package aoc26

import "core:fmt"
import "core:os"
import "core:strings"
import "core:terminal/ansi"
import "core:unicode/utf8"

@(private = "file")
parse_input :: proc() -> (grid: [][]rune, err: os.Error) {
	f := os.read_entire_file("inputs/day03.txt", context.temp_allocator) or_return
	input := strings.split(strings.trim_space(string(f)), "\n", context.temp_allocator)

	grid = make([][]rune, len(input), context.temp_allocator)

	for row, i in input {
		grid[i] = utf8.string_to_runes(row, context.temp_allocator) or_return
	}

	return grid, os.General_Error.None
}

@(private = "file")
part1 :: proc(input: [][]rune) {
	fmt.println("Day 3, Part 1")

	height := len(input)
	width := len(input[0])

	total_squares := 0

	for y in 0 ..< height {
		for x in 0 ..< width {
			if input[y][x] != '#' {
				continue
			}

			max_side := min(width - 1 - x, height - 1 - y)

			for side in 1 ..= max_side {
				if input[y][x + side] == '#' &&
				   input[y + side][x] == '#' &&
				   input[y + side][x + side] == '#' {
					total_squares += 1
				}
			}
		}
	}

	fmt.printfln(
		"There are %s%i%s squares.",
		ansi.sgr(ansi.BOLD),
		total_squares,
		ansi.sgr(ansi.RESET),
	)
}

@(private = "file")
part2 :: proc(input: [][]rune) {
	fmt.println("Day 3, Part 2")

	height := len(input)
	width := len(input[0])

	total_squares := 0

	for y in 0 ..< height {
		for x in 0 ..< width {
			if input[y][x] != '#' {
				continue
			}

			for dx in 1 ..< width {
				for dy in -(height - 1) ..< height {
					bx := -dy
					by := dx

					x2, y2 := x + dx, y + dy
					x3, y3 := x + bx, y + by
					x4, y4 := x + dx + bx, y + dy + by

					if x2 < 0 || x2 >= width || y2 < 0 || y2 >= height {
						continue
					}
					if x3 < 0 || x3 >= width || y3 < 0 || y3 >= height {
						continue
					}
					if x4 < 0 || x4 >= width || y4 < 0 || y4 >= height {
						continue
					}

					if y2 < y ||
					   (y2 == y && x2 < x) ||
					   y3 < y ||
					   (y3 == y && x3 < x) ||
					   y4 < y ||
					   (y4 == y && x4 < x) {
						continue
					}

					if input[y2][x2] != '#' || input[y3][x3] != '#' || input[y4][x4] != '#' {
						continue
					}

					total_squares += 1
				}
			}
		}
	}

	fmt.printfln(
		"There are %s%i%s squares.",
		ansi.sgr(ansi.BOLD),
		total_squares,
		ansi.sgr(ansi.RESET),
	)
}

day03_run :: proc(part: int) -> os.Error {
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
