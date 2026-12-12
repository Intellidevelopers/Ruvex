package api

import "github.com/gofiber/fiber/v2"

func NewRouter() *fiber.App {
	router := fiber.New()
	router.Get("/health", health)
	router.Get("/slug", slug)
	return router
}

func health(c *fiber.Ctx) error {
	return c.JSON(fiber.Map{"status": "ok"})
}
