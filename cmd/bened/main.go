// Command bened runs the local BENE API and WebSocket server for development.
package main

import (
	"flag"
	"log/slog"
	"net/http"
	"os"

	"github.com/Breno-Benevenuto/bene/internal/api"
	"github.com/Breno-Benevenuto/bene/internal/limit"
	"github.com/Breno-Benevenuto/bene/internal/party"
	"github.com/Breno-Benevenuto/bene/internal/provider"
	"github.com/Breno-Benevenuto/bene/internal/realtime"
	"github.com/Breno-Benevenuto/bene/internal/store/memory"
)

func main() {
	addr := flag.String("addr", "127.0.0.1:8787", "listen address")
	flag.Parse()

	log := slog.New(slog.NewJSONHandler(os.Stdout, &slog.HandlerOptions{Level: slog.LevelInfo}))
	mem := memory.New()
	srv := &api.Server{
		Parties: &party.Service{
			Store:  mem,
			Limits: limit.Default(),
			Log:    log,
		},
		Providers: provider.Default(),
		Hub:       realtime.New(),
		Limits:    limit.Default(),
		Log:       log,
	}
	log.Info("bened.listening", "addr", *addr)
	if err := http.ListenAndServe(*addr, srv.Handler()); err != nil {
		log.Error("bened.exit", "err", err)
		os.Exit(1)
	}
}