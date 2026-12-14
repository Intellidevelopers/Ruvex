package api

import (
	"github.com/gofiber/fiber/v2"

	"example.com/{{ project_name }}/internal/features/core"
	// ruvex:imports
)

func NewRouter() *fiber.App {
	router := fiber.New()
	core.Register(router.Group(""))
	// ruvex:features
	return router
}
