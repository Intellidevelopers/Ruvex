package text

import "testing"

func TestSlug(t *testing.T) {
	if got := Slug("  My First API! "); got != "my-first-api" {
		t.Fatalf("unexpected slug %q", got)
	}
	if got := Slug("..."); got != "" {
		t.Fatalf("expected an empty slug, got %q", got)
	}
}
