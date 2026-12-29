// Package api is the HTTP and WebSocket surface. Local bene server and future Lambda handlers share types.
package api

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"log/slog"
	"net/http"
	"strings"

	"github.com/Breno-Benevenuto/bene/internal/id"
	"github.com/Breno-Benevenuto/bene/internal/limit"
	"github.com/Breno-Benevenuto/bene/internal/party"
	"github.com/Breno-Benevenuto/bene/internal/provider"
	"github.com/Breno-Benevenuto/bene/internal/realtime"
	"github.com/gorilla/websocket"
)

// Server wires routes.
type Server struct {
	Parties   *party.Service
	Providers *provider.Registry
	Hub       *realtime.Hub
	Limits    limit.Set
	Log       *slog.Logger
}

var upgrader = websocket.Upgrader{
	CheckOrigin: func(r *http.Request) bool { return true },
}

// Handler returns the root mux.
func (s *Server) Handler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /health", s.handleHealth)
	mux.HandleFunc("GET /v1/providers", s.handleProviders)
	mux.HandleFunc("POST /v1/parties", s.handleCreate)
	mux.HandleFunc("POST /v1/parties/{code}/join", s.handleJoin)
	mux.HandleFunc("POST /v1/parties/{code}/leave", s.handleLeave)
	mux.HandleFunc("GET /v1/parties/{code}", s.handleGet)
	mux.HandleFunc("POST /v1/parties/{code}/control/{action}", s.handleControl)
	mux.HandleFunc("GET /v1/ws", s.handleWS)
	return mux
}

func (s *Server) handleHealth(w http.ResponseWriter, _ *http.Request) {
	writeJSON(w, http.StatusOK, map[string]string{"status": "ok"})
}

func (s *Server) handleProviders(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, http.StatusOK, map[string]any{"providers": s.Providers.List()})
}

func (s *Server) handleCreate(w http.ResponseWriter, r *http.Request) {
	session := sessionFrom(r)
	var body struct {
		Nickname string `json:"nickname"`
	}
	if err := readJSON(r, &body); err != nil {
		writeErr(w, err)
		return
	}
	ctx := party.WithRequestID(r.Context(), requestID(r))
	view, err := s.Parties.Create(ctx, session, body.Nickname)
	if err != nil {
		writeErr(w, err)
		return
	}
	s.push(ctx, view.Code, "party.updated", view)
	writeJSON(w, http.StatusCreated, view)
}

func (s *Server) handleJoin(w http.ResponseWriter, r *http.Request) {
	session := sessionFrom(r)
	code := party.NormalizeCode(r.PathValue("code"))
	var body struct {
		Nickname string `json:"nickname"`
	}
	if err := readJSON(r, &body); err != nil {
		writeErr(w, err)
		return
	}
	ctx := party.WithRequestID(r.Context(), requestID(r))
	view, err := s.Parties.Join(ctx, code, session, body.Nickname)
	if err != nil {
		writeErr(w, err)
		return
	}
	s.push(ctx, view.Code, "party.updated", view)
	writeJSON(w, http.StatusOK, view)
}

func (s *Server) handleLeave(w http.ResponseWriter, r *http.Request) {
	session := sessionFrom(r)
	code := party.NormalizeCode(r.PathValue("code"))
	ctx := party.WithRequestID(r.Context(), requestID(r))
	out, err := s.Parties.Leave(ctx, code, session)
	if err != nil {
		writeErr(w, err)
		return
	}
	if out.Closed {
		s.Hub.Broadcast(code, realtime.Event{Type: "party.closed", Data: map[string]string{"code": code}})
	} else if view, err := s.Parties.PublicView(ctx, code); err == nil {
		s.push(ctx, code, "party.updated", view)
	}
	writeJSON(w, http.StatusOK, map[string]any{"closed": out.Closed, "newHost": out.NewHost})
}

func (s *Server) handleGet(w http.ResponseWriter, r *http.Request) {
	session := sessionFrom(r)
	code := party.NormalizeCode(r.PathValue("code"))
	ctx := party.WithRequestID(r.Context(), requestID(r))
	view, err := s.Parties.Get(ctx, code, session)
	if err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, http.StatusOK, view)
}

func (s *Server) handleControl(w http.ResponseWriter, r *http.Request) {
	session := sessionFrom(r)
	code := party.NormalizeCode(r.PathValue("code"))
	action := r.PathValue("action")
	ctx := party.WithRequestID(r.Context(), requestID(r))
	err := s.Parties.Control(ctx, code, session, action)
	if err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, http.StatusAccepted, map[string]string{"status": "queued"})
}

func (s *Server) handleWS(w http.ResponseWriter, r *http.Request) {
	session := sessionFrom(r)
	code := party.NormalizeCode(r.URL.Query().Get("code"))
	connID := r.URL.Query().Get("conn")
	if connID == "" {
		var err error
		connID, err = id.New()
		if err != nil {
			http.Error(w, "conn", http.StatusInternalServerError)
			return
		}
	}
	ctx := party.WithRequestID(r.Context(), requestID(r))
	view, err := s.Parties.Connect(ctx, code, session, connID)
	if err != nil {
		writeErr(w, err)
		return
	}
	ws, err := upgrader.Upgrade(w, r, nil)
	if err != nil {
		return
	}
	s.Hub.Register(code, connID, ws)
	s.Hub.Broadcast(code, realtime.Event{Type: "member.connected", Data: map[string]string{"connId": connID}})
	payload, _ := json.Marshal(realtime.Event{Type: "party.snapshot", Data: view})
	_ = ws.WriteMessage(websocket.TextMessage, payload)
	go func() {
		defer func() {
			s.Hub.Unregister(connID)
			_ = s.Parties.Disconnect(context.Background(), connID)
		}()
		for {
			if _, _, err := ws.ReadMessage(); err != nil {
				return
			}
		}
	}()
}

func (s *Server) push(ctx context.Context, code, typ string, view party.View) {
	s.Hub.Broadcast(code, realtime.Event{Type: typ, Data: view})
}

func sessionFrom(r *http.Request) string {
	return strings.TrimSpace(r.Header.Get("X-Bene-Session"))
}

func requestID(r *http.Request) string {
	if id := strings.TrimSpace(r.Header.Get("X-Request-Id")); id != "" {
		return id
	}
	rid, err := id.New()
	if err != nil {
		return "unknown"
	}
	return rid
}

func readJSON(r *http.Request, dst any) error {
	lim := limit.Default().MaxBodyBytes
	if s := r.ContentLength; s > 0 && s > lim {
		return party.ErrInvalid
	}
	body, err := io.ReadAll(io.LimitReader(r.Body, lim+1))
	if err != nil {
		return err
	}
	if int64(len(body)) > lim {
		return party.ErrInvalid
	}
	if len(body) == 0 {
		return nil
	}
	return json.Unmarshal(body, dst)
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

func writeErr(w http.ResponseWriter, err error) {
	status := http.StatusInternalServerError
	code := "internal"
	msg := "unexpected error"
	switch {
	case errors.Is(err, party.ErrInvalid):
		status, code, msg = http.StatusBadRequest, "invalid", "invalid request"
	case errors.Is(err, party.ErrNotFound):
		status, code, msg = http.StatusNotFound, "not_found", "party not found"
	case errors.Is(err, party.ErrForbidden):
		status, code, msg = http.StatusForbidden, "forbidden", "not allowed"
	case errors.Is(err, party.ErrFull):
		status, code, msg = http.StatusConflict, "full", "party is full"
	case errors.Is(err, party.ErrNickTaken):
		status, code, msg = http.StatusConflict, "nickname_taken", "nickname already in use"
	case errors.Is(err, party.ErrLimited):
		status, code, msg = http.StatusTooManyRequests, "limited", "rate or quota exceeded"
	case errors.Is(err, party.ErrUnavailable):
		status, code, msg = http.StatusNotImplemented, "not_ready", "playback is not available yet"
	}
	writeJSON(w, status, map[string]string{"code": code, "message": msg, "error": err.Error()})
}