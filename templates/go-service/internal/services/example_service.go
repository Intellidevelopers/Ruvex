package services

import (
	"encoding/json"
	"net/http"
)

func exampleService(w http.ResponseWriter, _ *http.Request) {
	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(map[string]string{"service": "example"})
}
