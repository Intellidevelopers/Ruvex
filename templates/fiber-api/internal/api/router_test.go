package api

import (
	"net/http/httptest"
	"testing"
)

func TestHealth(t *testing.T) {
	req := httptest.NewRequest("GET", "/health", nil)
	resp, err := NewRouter().Test(req)
	if err != nil {
		t.Fatal(err)
	}
	defer resp.Body.Close()
	code := resp.StatusCode
	if code != 200 {
		t.Fatalf("health status = %d", code)
	}
}
