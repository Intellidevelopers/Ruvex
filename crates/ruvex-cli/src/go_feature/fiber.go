package __package__

import (
	"net/http"

	"github.com/gofiber/fiber/v2"
)

func Register(group fiber.Router) {
	group.Get("/preview", previewTitle)
}

func previewTitle(c *fiber.Ctx) error {
	result, err := preview(c.Query("title"))
	if err != nil {
		return c.Status(http.StatusBadRequest).JSON(fiber.Map{"error": err.Error()})
	}
	return c.JSON(result)
}
