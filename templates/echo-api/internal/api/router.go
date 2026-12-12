package api

import "github.com/labstack/echo/v4"

func NewRouter() *echo.Echo {
	router := echo.New()
	router.GET("/health", health)
	router.GET("/slug", slug)
	return router
}

func health(c echo.Context) error {
	return c.JSON(200, map[string]string{"status": "ok"})
}
