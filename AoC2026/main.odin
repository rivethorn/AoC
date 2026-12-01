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

	switch opt.day {
	case:
		fmt.eprintln(ansi.color("Unsupported day.", ansi.FG_RED))
	}

	fmt.println(opt)
}
