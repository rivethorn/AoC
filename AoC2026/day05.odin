package aoc26

import "core:fmt"
import "core:os"
import "core:terminal/ansi"

Button_Append    :: 0
Button_Multiply  :: 1
Button_Divide    :: 2
Button_Replace   :: 3
Button_Octal     :: 4
Button_Backspace :: 5

MAX_VALUE   :: 9999
STATE_COUNT :: MAX_VALUE + 1

Button :: struct {
	kind: int,
	a   : int,
	b   : int,
}

@(private = "file")
parse_int :: proc(s: string) -> int {
	result := 0

	for c in s {
		result = result * 10 + int(c - '0')
	}

	return result
}

@(private = "file")
parse_input :: proc() -> (buttons: []Button, count: int, err: os.Error) {
	input := os.read_entire_file("inputs/day05.txt", context.temp_allocator) or_return

	buttons = make([]Button, len(input), context.temp_allocator)

	i := 0

	for i < len(input) {
		for i < len(input) &&
		    (input[i] == ' ' || input[i] == '\n' || input[i] == '\r' || input[i] == '\t') {
			i += 1
		}

		if i >= len(input) {
			break
		}

		if input[i] != '[' {
			i += 1
			continue
		}

		start := i + 1

		for i < len(input) && input[i] != ']' {
			i += 1
		}

		if i >= len(input) {
			break
		}

		token := string(input[start:i])
		button := Button{}

		if token == "oct" {
			button.kind = Button_Octal
		} else if token == "bksp" {
			button.kind = Button_Backspace
		} else if token[0] == '*' {
			button.kind = Button_Multiply
			button.a = parse_int(token[1:])
		} else if token[0] == '/' {
			button.kind = Button_Divide
			button.a = parse_int(token[1:])
		} else {
			arrow := -1

			for j in 0 ..< len(token) - 1 {
				if token[j] == '-' && token[j + 1] == '>' {
					arrow = j
					break
				}
			}

			if arrow >= 0 {
				button.kind = Button_Replace
				button.a = parse_int(token[:arrow])
				button.b = parse_int(token[arrow + 2:])
			} else {
				button.kind = Button_Append
				button.a = parse_int(token)
			}
		}

		buttons[count] = button
		count += 1
		i += 1
	}

	return buttons, count, os.General_Error.None
}

@(private = "file")
apply_button :: proc(value: int, button: Button) -> int {
	switch button.kind {
	case Button_Append:
		if value == 0 {
			return button.a
		}

		return value * 10 + button.a

	case Button_Multiply:
		return value * button.a

	case Button_Divide:
		if button.a == 0 {
			return value
		}

		return value / button.a

	case Button_Replace:
		result := 0
		place := 1
		remaining := value

		if remaining == 0 {
			if button.a == 0 {
				return button.b
			}
			return 0
		}

		for remaining > 0 {
			digit := remaining % 10

			if digit == button.a {
				digit = button.b
			}

			result += digit * place
			place *= 10
			remaining /= 10
		}

		return result

	case Button_Octal:
		if value == 0 {
			return 0
		}

		result := 0
		place := 1
		remaining := value

		for remaining > 0 {
			result += (remaining % 8) * place
			place *= 10
			remaining /= 8
		}

		return result

	case Button_Backspace:
		return value / 10
	}

	return value
}

@(private = "file")
contains :: proc(values: []int, count: int, value: int) -> bool {
	for i in 0 ..< count {
		if values[i] == value {
			return true
		}
	}

	return false
}

@(private = "file")
part1 :: proc(buttons: []Button) {
	fmt.println("Day 5, Part 1")

	button_count := len(buttons)

	capacity :=
		1 + button_count + button_count * button_count + button_count * button_count * button_count

	visited := make([]int, capacity, context.temp_allocator)
	frontier := make([]int, capacity, context.temp_allocator)
	next := make([]int, capacity, context.temp_allocator)

	visited_count := 1
	frontier_count := 1

	visited[0] = 0
	frontier[0] = 0

	for _ in 0 ..< 3 {
		next_count := 0

		for i in 0 ..< frontier_count {
			current := frontier[i]

			for button in buttons {
				result := apply_button(current, button)

				if contains(visited[:], visited_count, result) {
					continue
				}

				visited[visited_count] = result
				visited_count += 1

				next[next_count] = result
				next_count += 1
			}
		}

		temp := frontier
		frontier = next
		next = temp

		frontier_count = next_count
	}

	total := 0

	for value in visited[:visited_count] {
		total += value
	}

	fmt.printfln(
		"Sum of reachable numbers: %s%i%s",
		ansi.sgr(ansi.BOLD),
		total,
		ansi.sgr(ansi.RESET),
	)
}

@(private = "file")
part2 :: proc(buttons: []Button) {
	fmt.println("Day 5, Part 2")

	visited := make([]bool, STATE_COUNT, context.temp_allocator)
	queue := make([]int, STATE_COUNT, context.temp_allocator)

	head := 0
	tail := 1

	visited[0] = true
	queue[0] = 0

	for head < tail {
		current := queue[head]
		head += 1

		for button in buttons {
			result := apply_button(current, button)

			if result > MAX_VALUE || result < 0 {
				result = current
			}

			if visited[result] {
				continue
			}

			visited[result] = true
			queue[tail] = result
			tail += 1
		}
	}

	total := 0

	for value in 0 ..= MAX_VALUE {
		if visited[value] {
			total += value
		}
	}

	fmt.printfln(
		"Sum of reachable numbers: %s%i%s",
		ansi.sgr(ansi.BOLD),
		total,
		ansi.sgr(ansi.RESET),
	)
}

day05_run :: proc(part: int) -> os.Error {
	buttons, button_count := parse_input() or_return

	switch part {
	case 1:
		part1(buttons[:button_count])
	case 2:
		part2(buttons[:button_count])
	case:
		part1(buttons[:button_count])
		part2(buttons[:button_count])
	}

	return os.General_Error.None
}
