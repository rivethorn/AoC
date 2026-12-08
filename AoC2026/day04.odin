package aoc26

import "core:fmt"
import "core:os"
import "core:strings"
import "core:terminal/ansi"
import "core:unicode/utf8"

@(private = "file")
parse_input :: proc() -> (input: string, err: os.Error) {
	f := os.read_entire_file("inputs/day04.txt", context.temp_allocator) or_return
	input = string(f)
	return input, os.General_Error.None
}

@(private = "file")
minimum_instructions :: proc(barcode: string) -> int {
	n := len(barcode)

	if n == 0 {
		return 0
	}

	expected := make([]u8, n, context.temp_allocator)

	for k in 1 ..= n {
		valid := true

		for i in 0 ..< k {
			expected[i] = 0
		}

		for i in 0 ..< n {
			color := barcode[i]

			if color == '?' {
				continue
			}

			slot := i % k

			if expected[slot] == 0 {
				expected[slot] = color
			} else if expected[slot] != color {
				valid = false
				break
			}
		}

		if valid {
			return k
		}
	}

	return n
}

@(private = "file")
part1 :: proc(input: string) {
	fmt.println("Day 4, Part 1")

	lines := strings.split(strings.trim_space(input), "\n", context.temp_allocator)

	total := 0

	for line in lines {
		barcode := strings.trim_space(line)

		if len(barcode) == 0 {
			continue
		}

		total += minimum_instructions(barcode)
	}

	fmt.printfln(
		"Total instructions required: %s%i%s",
		ansi.sgr(ansi.BOLD),
		total,
		ansi.sgr(ansi.RESET),
	)
}

@(private = "file")
part2 :: proc(input: string) {
	fmt.println("Day 4, Part 2")

	barcode_buffer := make([]rune, len(input), context.temp_allocator)
	count := 0

	for c in input {
		if c == '\n' || c == '\r' {
			continue
		}

		barcode_buffer[count] = c
		count += 1
	}

	barcode, _ := utf8.runes_to_string(barcode_buffer[:count])
	defer delete(barcode)

	total := minimum_instructions(barcode)

	fmt.printfln(
		"Minimum instructions required: %s%i%s",
		ansi.sgr(ansi.BOLD),
		total,
		ansi.sgr(ansi.RESET),
	)
}

day04_run :: proc(part: int) -> os.Error {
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
