package main

import (
	"encoding/json"
	"log"
	"net/http"

	"example.com/{{ project_name }}/internal/services"
)

func routes() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("/health", func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodGet {
			http.Error(w, "method not allowed", http.StatusMethodNotAllowed)
			return
		}
		w.Header().Set("Content-Type", "application/json")
		if err := json.NewEncoder(w).Encode(map[string]string{"status": "ok"}); err != nil {
			log.Printf("health response: %v", err)
		}
	})
	mux.HandleFunc("GET /slug", slug)
	services.Register(mux)
	return mux
}
