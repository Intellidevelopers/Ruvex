package api

import (
	"github.com/labstack/echo/v4"

	"example.com/{{ project_name }}/internal/features/core"
	// ruvex:imports
)

func NewRouter() *echo.Echo {
	router := echo.New()
	core.Register(router.Group(""))
	// ruvex:features
	return router
}
