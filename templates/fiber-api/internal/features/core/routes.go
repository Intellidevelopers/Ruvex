package core

import "github.com/gofiber/fiber/v2"

func Register(group fiber.Router) {
	group.Get("/health", health)
	group.Get("/slug", slug)
}

func health(c *fiber.Ctx) error {
	return c.JSON(fiber.Map{"status": "ok"})
}
