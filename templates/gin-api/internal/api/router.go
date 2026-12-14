package api

import (
	"github.com/gin-gonic/gin"

	"example.com/{{ project_name }}/internal/features/core"
	// ruvex:imports
)

func NewRouter() *gin.Engine {
	router := gin.Default()
	core.Register(router.Group(""))
	// ruvex:features
	return router
}
