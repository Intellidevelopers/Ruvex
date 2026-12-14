package main

var commands = map[string]func([]string) error{
	"greet": cmdGreet,
	// ruvex:commands
}
