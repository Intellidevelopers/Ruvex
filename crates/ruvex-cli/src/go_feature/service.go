package __package__

import (
	"errors"
	"strings"
	"unicode/utf8"

	"__module__/internal/text"
)

type previewResult struct {
	Title string `json:"title"`
	Slug  string `json:"slug"`
}

func preview(title string) (previewResult, error) {
	title = strings.TrimSpace(title)
	if title == "" || utf8.RuneCountInString(title) > 120 {
		return previewResult{}, errors.New("provide a title between 1 and 120 characters")
	}
	slug := text.Slug(title)
	if slug == "" {
		return previewResult{}, errors.New("include at least one ASCII letter or digit")
	}
	return previewResult{Title: title, Slug: slug}, nil
}
