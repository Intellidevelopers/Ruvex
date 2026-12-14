package core

import (
	"example.com/{{ project_name }}/internal/text"
	"github.com/gin-gonic/gin"
)

func slug(c *gin.Context) {
	value := text.Slug(c.Query("title"))
	if value == "" {
		c.JSON(400, gin.H{"error": "provide a title"})
		return
	}
	c.JSON(200, gin.H{"slug": value})
}
