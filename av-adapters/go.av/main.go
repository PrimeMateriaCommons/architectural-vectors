package main

import (
	"encoding/json"
	"fmt"
	"net/http"
)

type GovernanceStatus struct {
	Service string `json:"service"`
	Status  string `json:"status"`
	Version string `json:"version"`
}

func healthHandler(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(GovernanceStatus{
		Service: "prismex-go-governance",
		Status:  "ENFORCED_AND_SAFE",
		Version: "1.0.0",
	})
}

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("/health", healthHandler)
	fmt.Println("PrismEX Go Governance Node listening on :8080...")
	http.ListenAndServe(":8080", mux)
}
