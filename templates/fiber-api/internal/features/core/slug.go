package core

import (
	"example.com/{{ project_name }}/internal/text"
	"github.com/gofiber/fiber/v2"
)

func slug(c *fiber.Ctx) error {
	value := text.Slug(c.Query("title"))
	if value == "" {
		return c.Status(400).JSON(fiber.Map{"error": "provide a title"})
	}
	return c.JSON(fiber.Map{"slug": value})
}
