package api

import (
	"net/http/httptest"
	"testing"
)

func TestHealth(t *testing.T) {
	req := httptest.NewRequest("GET", "/health", nil)
	resp := httptest.NewRecorder()
	NewRouter().ServeHTTP(resp, req)
	code := resp.Code
	if code != 200 {
		t.Fatalf("health status = %d", code)
	}
}
