package core

import (
	"example.com/{{ project_name }}/internal/text"
	"github.com/labstack/echo/v4"
)

func slug(c echo.Context) error {
	value := text.Slug(c.QueryParam("title"))
	if value == "" {
		return c.JSON(400, map[string]string{"error": "provide a title"})
	}
	return c.JSON(200, map[string]string{"slug": value})
}
