package __package__

import "testing"

func TestPreview(t *testing.T) {
	result, err := preview(" Weekly Summary ")
	if err != nil || result.Title != "Weekly Summary" || result.Slug != "weekly-summary" {
		t.Fatalf("unexpected preview: %+v, %v", result, err)
	}
	if _, err := preview("---"); err == nil {
		t.Fatal("expected a validation error")
	}
}
