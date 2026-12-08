package aoc26

import "core:fmt"
import "core:os"
import "core:strings"

@(private = "file")
parse_int :: proc(s: string) -> int {
	result := 0

	for c in strings.trim_space(s) {
		result = result * 10 + int(c - '0')
	}

	return result
}

@(private = "file")
abs_int :: proc(n: int) -> int {
	if n < 0 {
		return -n
	}
	return n
}

@(private = "file")
manhattan :: proc(x1, y1, x2, y2: int) -> int {
	return abs_int(x1 - x2) + abs_int(y1 - y2)
}

@(private = "file")
parse_input :: proc(
) -> (
	adjacency: [][4]int,
	degree: []int,
	size: int,
	valid: bool,
	err: os.Error,
) {
	file := os.read_entire_file("inputs/day06.txt", context.temp_allocator) or_return
	lines := strings.split(strings.trim_space(string(file)), "\n", context.temp_allocator)

	max_id := 0

	for &line in lines {
		line = strings.trim_space(line)

		if len(line) == 0 {
			continue
		}

		parts := strings.split(line, "-", context.temp_allocator)

		if len(parts) != 2 {
			return nil, nil, 0, false, os.General_Error.None
		}

		source := parse_int(parts[0])
		max_id = max(max_id, source)

		neighbors := strings.split(parts[1], ",", context.temp_allocator)

		for neighbor in neighbors {
			max_id = max(max_id, parse_int(neighbor))
		}
	}

	size = max_id + 1

	adjacency = make([][4]int, size, context.temp_allocator)
	degree = make([]int, size, context.temp_allocator)

	for &line in lines {
		line = strings.trim_space(line)

		if len(line) == 0 {
			continue
		}

		parts := strings.split(line, "-", context.temp_allocator)
		source := parse_int(parts[0])

		neighbors := strings.split(parts[1], ",", context.temp_allocator)

		for neighbor in neighbors {
			target := parse_int(neighbor)

			if source == target || source < 0 || target < 0 {
				return adjacency, degree, size, false, os.General_Error.None
			}

			exists := false

			for i in 0 ..< degree[source] {
				if adjacency[source][i] == target {
					exists = true
					break
				}
			}

			if exists {
				continue
			}

			if degree[source] >= 4 || degree[target] >= 4 {
				return adjacency, degree, size, false, os.General_Error.None
			}

			adjacency[source][degree[source]] = target
			degree[source] += 1

			adjacency[target][degree[target]] = source
			degree[target] += 1
		}
	}

	return adjacency, degree, size, true, os.General_Error.None
}

@(private = "file")
bfs :: proc(start: int, adjacency: [][4]int, degree: []int, size: int) -> []int {
	distance := make([]int, size, context.temp_allocator)
	queue := make([]int, size, context.temp_allocator)

	for i in 0 ..< size {
		distance[i] = -1
	}

	head := 0
	tail := 1

	distance[start] = 0
	queue[0] = start

	for head < tail {
		current := queue[head]
		head += 1

		for i in 0 ..< degree[current] {
			neighbor := adjacency[current][i]

			if distance[neighbor] != -1 {
				continue
			}

			distance[neighbor] = distance[current] + 1
			queue[tail] = neighbor
			tail += 1
		}
	}

	return distance
}

@(private = "file")
find_corners :: proc(degree: []int) -> (corners: [4]int, valid: bool) {
	count := 0

	for id in 0 ..< len(degree) {
		if degree[id] == 2 {
			if count >= 4 {
				return corners, false
			}

			corners[count] = id
			count += 1
		}
	}

	return corners, count == 4
}

@(private = "file")
part1 :: proc(adjacency: [][4]int, degree: []int, size: int) {
	fmt.println("Day 6, Part 1")

	corners, valid := find_corners(degree)

	if !valid {
		fmt.println("Could not identify exactly four corners.")
		return
	}

	farthest := make([]int, size, context.temp_allocator)

	for corner in corners {
		distance := bfs(corner, adjacency, degree, size)

		for id in 0 ..< size {
			if degree[id] == 0 {
				continue
			}

			if distance[id] < 0 {
				fmt.println("The graph is disconnected.")
				return
			}

			farthest[id] = max(farthest[id], distance[id])
		}
	}

	best_distance := max(int)
	center_count := 0
	center_id := -1

	for id in 0 ..< size {
		if degree[id] == 0 {
			continue
		}

		if farthest[id] < best_distance {
			best_distance = farthest[id]
			center_id = id
			center_count = 1
		} else if farthest[id] == best_distance {
			center_count += 1
		}
	}

	if center_count != 1 {
		fmt.printfln("Expected one center, found %i.", center_count)
		return
	}

	fmt.printfln("Center light ID: %i", center_id)
}

@(private = "file")
reconstruct_grid :: proc(
	adjacency: [][4]int,
	degree: []int,
	size: int,
) -> (
	grid_u: []int,
	grid_v: []int,
	width: int,
	height: int,
	valid: bool,
) {
	corners, corners_valid := find_corners(degree)

	if !corners_valid {
		return nil, nil, 0, 0, false
	}

	origin := corners[0]

	d_origin := bfs(origin, adjacency, degree, size)

	opposite := -1
	opposite_distance := -1
	opposite_count := 0

	for corner in corners {
		if corner == origin {
			continue
		}

		d := d_origin[corner]

		if d > opposite_distance {
			opposite = corner
			opposite_distance = d
			opposite_count = 1
		} else if d == opposite_distance {
			opposite_count += 1
		}
	}

	if opposite_count != 1 {
		return nil, nil, 0, 0, false
	}

	corner_u := -1
	corner_v := -1

	for corner in corners {
		if corner != origin && corner != opposite {
			if corner_u == -1 {
				corner_u = corner
			} else {
				corner_v = corner
			}
		}
	}

	if corner_u == -1 || corner_v == -1 {
		return nil, nil, 0, 0, false
	}

	width = d_origin[corner_u] + 1
	height = d_origin[corner_v] + 1

	if width < 2 || height < 2 {
		return nil, nil, 0, 0, false
	}

	if d_origin[opposite] != width + height - 2 {
		return nil, nil, 0, 0, false
	}

	d_u := bfs(corner_u, adjacency, degree, size)
	d_v := bfs(corner_v, adjacency, degree, size)

	grid_u = make([]int, size, context.temp_allocator)
	grid_v = make([]int, size, context.temp_allocator)

	for id in 0 ..< size {
		grid_u[id] = -1
		grid_v[id] = -1
	}

	cells := make([]int, width * height, context.temp_allocator)

	for i in 0 ..< len(cells) {
		cells[i] = -1
	}

	light_count := 0

	for id in 0 ..< size {
		if degree[id] == 0 {
			continue
		}

		if d_origin[id] < 0 || d_u[id] < 0 || d_v[id] < 0 {
			return nil, nil, 0, 0, false
		}

		u_numerator := d_origin[id] - d_u[id] + width - 1
		v_numerator := d_origin[id] - d_v[id] + height - 1

		if u_numerator % 2 != 0 || v_numerator % 2 != 0 {
			return nil, nil, 0, 0, false
		}

		u := u_numerator / 2
		v := v_numerator / 2

		if u < 0 || u >= width || v < 0 || v >= height {
			return nil, nil, 0, 0, false
		}

		if d_origin[id] != u + v ||
		   d_u[id] != (width - 1 - u) + v ||
		   d_v[id] != u + (height - 1 - v) {
			return nil, nil, 0, 0, false
		}

		cell := v * width + u

		if cells[cell] != -1 {
			return nil, nil, 0, 0, false
		}

		cells[cell] = id
		grid_u[id] = u
		grid_v[id] = v
		light_count += 1
	}

	if light_count != width * height {
		return nil, nil, 0, 0, false
	}

	for cell in cells {
		if cell == -1 {
			return nil, nil, 0, 0, false
		}
	}

	for id in 0 ..< size {
		if degree[id] == 0 {
			continue
		}

		for i in 0 ..< degree[id] {
			neighbor := adjacency[id][i]

			if manhattan(grid_u[id], grid_v[id], grid_u[neighbor], grid_v[neighbor]) != 1 {
				return nil, nil, 0, 0, false
			}
		}
	}

	return grid_u, grid_v, width, height, true
}

@(private = "file")
part2 :: proc(adjacency: [][4]int, degree: []int, size: int) {
	fmt.println("Day 6, Part 2")

	A_ID      :: 1
	B_ID      :: 2
	C_ID      :: 3
	TARGET_ID :: 2026

	A_X, A_Y :: 47, 30
	B_X, B_Y :: 29, 59
	C_X, C_Y :: 56, 35

	if TARGET_ID >= size ||
	   A_ID >= size ||
	   B_ID >= size ||
	   C_ID >= size ||
	   degree[TARGET_ID] == 0 ||
	   degree[A_ID] == 0 ||
	   degree[B_ID] == 0 ||
	   degree[C_ID] == 0 {
		fmt.println("One or more required light IDs do not exist.")
		return
	}

	grid_u, grid_v, width, height, valid := reconstruct_grid(adjacency, degree, size)

	if !valid {
		fmt.println("Could not reconstruct a complete rectangular grid.")
		return
	}

	fmt.printfln("Reconstructed grid: %i x %i", width, height)

	transform_count := 0
	answer_x := 0
	answer_y := 0

	for ex_x in -1 ..= 1 {
		for ex_y in -1 ..= 1 {
			if abs_int(ex_x) + abs_int(ex_y) != 1 {
				continue
			}

			for ey_x in -1 ..= 1 {
				for ey_y in -1 ..= 1 {
					if abs_int(ey_x) + abs_int(ey_y) != 1 {
						continue
					}

					if ex_x * ey_x + ex_y * ey_y != 0 {
						continue
					}

					offset_x := A_X - (ex_x * grid_u[A_ID] + ey_x * grid_v[A_ID])
					offset_y := A_Y - (ex_y * grid_u[A_ID] + ey_y * grid_v[A_ID])

					bx := ex_x * grid_u[B_ID] + ey_x * grid_v[B_ID] + offset_x
					by := ex_y * grid_u[B_ID] + ey_y * grid_v[B_ID] + offset_y

					if bx != B_X || by != B_Y {
						continue
					}

					cx := ex_x * grid_u[C_ID] + ey_x * grid_v[C_ID] + offset_x
					cy := ex_y * grid_u[C_ID] + ey_y * grid_v[C_ID] + offset_y

					if cx != C_X || cy != C_Y {
						continue
					}

					transform_count += 1

					answer_x = ex_x * grid_u[TARGET_ID] + ey_x * grid_v[TARGET_ID] + offset_x
					answer_y = ex_y * grid_u[TARGET_ID] + ey_y * grid_v[TARGET_ID] + offset_y
				}
			}
		}
	}

	if transform_count == 0 {
		fmt.println("No grid orientation matches the known coordinates.")
		return
	}

	if transform_count != 1 {
		fmt.printfln("Grid orientation is ambiguous: %i transforms match.", transform_count)
		return
	}

	fmt.printfln("Light %i coordinates: (%i, %i)", TARGET_ID, answer_x, answer_y)
}

day06_run :: proc(part: int) -> os.Error {
	adjacency, degree, size, valid := parse_input() or_return

	if !valid {
		fmt.println("Invalid grid input.")
		return os.General_Error.None
	}

	switch part {
	case 1:
		part1(adjacency, degree, size)

	case 2:
		part2(adjacency, degree, size)

	case:
		part1(adjacency, degree, size)
		part2(adjacency, degree, size)
	}

	return os.General_Error.None
}
