package __package__

import (
	"net/http"

	"github.com/gin-gonic/gin"
)

func Register(group *gin.RouterGroup) {
	group.GET("/preview", previewTitle)
}

func previewTitle(c *gin.Context) {
	result, err := preview(c.Query("title"))
	if err != nil {
		c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
		return
	}
	c.JSON(http.StatusOK, result)
}
