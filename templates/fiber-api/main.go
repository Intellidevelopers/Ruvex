package main

import (
	"example.com/{{ project_name }}/internal/api"
	"log"
	"os"
)

func main() {
	address := os.Getenv("LISTEN_ADDR")
	if address == "" {
		address = "127.0.0.1:3000"
	}
	router := api.NewRouter()
	if err := router.Listen(address); err != nil {
		log.Fatal(err)
	}
}
