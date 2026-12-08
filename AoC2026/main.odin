package aoc26

import "core:mem"
import "core:flags"
import "core:fmt"
import "core:os"
import "core:terminal/ansi"
import "core:time"

Option :: struct {
	day:  int `args:"pos=0,required" usage:"Which day?"`,
	part: int `usage:"Which part?"`,
}

main :: proc() {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	context.allocator = mem.tracking_allocator(&track)

	defer {
		if len(track.allocation_map) > 0 {
			fmt.eprintf("=== %v allocations not freed: ===\n", len(track.allocation_map))
			for _, entry in track.allocation_map {
				fmt.eprintf("- %v bytes @ %v\n", entry.size, entry.location)
			}
		}
		if len(track.bad_free_array) > 0 {
			fmt.eprintf("=== %v incorrect frees: ===\n", len(track.bad_free_array))
			for entry in track.bad_free_array {
				fmt.eprintf("- %p @ %v\n", entry.memory, entry.location)
			}
		}
		mem.tracking_allocator_destroy(&track)
	}

	opt: Option
	flags.parse_or_exit(&opt, os.args, color = .Auto)

	defer free_all(context.temp_allocator)

	start := time.tick_now()

	switch opt.day {
	case 1:
		if err := day01_run(opt.part); err != nil {
			fmt.eprint(ansi.color("Day01 error: ", ansi.FG_RED))
			fmt.eprintln(err)
		}
	case 2:
		if err := day02_run(opt.part); err != nil {
			fmt.eprint(ansi.color("Day02 error: ", ansi.FG_RED))
			fmt.eprintln(err)
		}
	case 3:
		if err := day03_run(opt.part); err != nil {
			fmt.eprint(ansi.color("Day03 error: ", ansi.FG_RED))
			fmt.eprintln(err)
		}
	case 4:
		if err := day04_run(opt.part); err != nil {
			fmt.eprint(ansi.color("Day04 error: ", ansi.FG_RED))
			fmt.eprintln(err)
		}
	case 5:
		if err := day05_run(opt.part); err != nil {
			fmt.eprint(ansi.color("Day05 error: ", ansi.FG_RED))
			fmt.eprintln(err)
		}
	case 6:
		if err := day06_run(opt.part); err != nil {
			fmt.eprint(ansi.color("Day06 error: ", ansi.FG_RED))
			fmt.eprintln(err)
		}
	case:
		fmt.eprintln(ansi.color("Unsupported day.", ansi.FG_RED))
	}

	elapsed := time.tick_since(start)

	fmt.println("Execution time:", elapsed)
}
