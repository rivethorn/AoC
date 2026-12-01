package aoc26

import "core:flags"
import "core:fmt"
import "core:os"
import "core:terminal/ansi"

Option :: struct {
	day:  int `args:"pos=0,required" usage:"Which day?"`,
	part: int `usage:"Which part?"`,
}

main :: proc() {
	opt: Option
	flags.parse_or_exit(&opt, os.args, color = .Auto)

	defer free_all(context.temp_allocator)

	switch opt.day {
	case 1:
		if d01_err := day01_run(opt.part); d01_err != nil {
			fmt.eprint(ansi.color("Day01 error: ", ansi.FG_RED))
			fmt.eprintln(d01_err)
		}
	case:
		fmt.eprintln(ansi.color("Unsupported day.", ansi.FG_RED))
	}
}
