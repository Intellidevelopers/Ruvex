package core

import "github.com/labstack/echo/v4"

func Register(group *echo.Group) {
	group.GET("/health", health)
	group.GET("/slug", slug)
}

func health(c echo.Context) error {
	return c.JSON(200, map[string]string{"status": "ok"})
}
