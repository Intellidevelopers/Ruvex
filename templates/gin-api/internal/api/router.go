package api

import "github.com/gin-gonic/gin"

func NewRouter() *gin.Engine {
	router := gin.Default()
	router.GET("/health", health)
	router.GET("/slug", slug)
	return router
}

func health(c *gin.Context) {
	c.JSON(200, gin.H{"status": "ok"})
}
