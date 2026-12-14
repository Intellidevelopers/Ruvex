package main

import (
	"flag"
	"fmt"
)

func cmdGreet(args []string) error {
	flags := flag.NewFlagSet("greet", flag.ContinueOnError)
	name := flags.String("name", "world", "name to greet")
	if err := flags.Parse(args); err != nil {
		return err
	}
	if flags.NArg() != 0 {
		return fmt.Errorf("unexpected argument %q", flags.Arg(0))
	}
	fmt.Println(greeting(*name))
	return nil
}
