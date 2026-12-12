package main

import (
	"encoding/json"
	"example.com/{{ project_name }}/internal/text"
	"net/http"
)

func slug(w http.ResponseWriter, r *http.Request) {
	value := text.Slug(r.URL.Query().Get("title"))
	if value == "" {
		http.Error(w, "provide a title", http.StatusBadRequest)
		return
	}
	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(map[string]string{"slug": value})
}
