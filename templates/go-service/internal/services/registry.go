package services

import "net/http"

func Register(mux *http.ServeMux) {
	mux.HandleFunc("GET /api/v1/example", exampleService)
	// ruvex:services
}
