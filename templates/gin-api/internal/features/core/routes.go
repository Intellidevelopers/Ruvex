package core

import "github.com/gin-gonic/gin"

func Register(group *gin.RouterGroup) {
	group.GET("/health", health)
	group.GET("/slug", slug)
}

func health(c *gin.Context) {
	c.JSON(200, gin.H{"status": "ok"})
}
