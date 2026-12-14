package __package__

import (
	"net/http"

	"github.com/labstack/echo/v4"
)

func Register(group *echo.Group) {
	group.GET("/preview", previewTitle)
}

func previewTitle(c echo.Context) error {
	result, err := preview(c.QueryParam("title"))
	if err != nil {
		return c.JSON(http.StatusBadRequest, map[string]string{"error": err.Error()})
	}
	return c.JSON(http.StatusOK, result)
}
