package main

import (
	"errors"
	"flag"
	"fmt"
	"os"
	"sort"
	"strings"
)

func main() {
	args := os.Args[1:]
	if len(args) > 0 {
		switch args[0] {
		case "-h", "--help", "-help":
			names := make([]string, 0, len(commands))
			for name := range commands {
				names = append(names, name)
			}
			sort.Strings(names)
			fmt.Println("Usage: {{ project_name }} [-name NAME] or COMMAND [flags]")
			fmt.Println("Commands:", strings.Join(names, ", "))
			return
		}
		if run, ok := commands[args[0]]; ok {
			finish(run(args[1:]))
			return
		}
	}
	finish(cmdGreet(args))
}

func finish(err error) {
	if err != nil && !errors.Is(err, flag.ErrHelp) {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(2)
	}
}
