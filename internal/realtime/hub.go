// Package realtime fans out party events to WebSocket clients.
package realtime

import (
	"encoding/json"
	"sync"

	"github.com/gorilla/websocket"
)

// Event is a server push message.
type Event struct {
	Type string      `json:"type"`
	Data interface{} `json:"data"`
}

type client struct {
	party  string
	connID string
	ws     *websocket.Conn
	send   chan []byte
}

// Hub tracks live sockets per party.
type Hub struct {
	mu      sync.RWMutex
	clients map[string]*client
}

// New returns an empty hub.
func New() *Hub {
	return &Hub{clients: map[string]*client{}}
}

// Register adds a socket. connID must be unique.
func (h *Hub) Register(partyCode, connID string, ws *websocket.Conn) {
	h.mu.Lock()
	defer h.mu.Unlock()
	if old, ok := h.clients[connID]; ok {
		close(old.send)
		_ = old.ws.Close()
	}
	c := &client{party: partyCode, connID: connID, ws: ws, send: make(chan []byte, 16)}
	h.clients[connID] = c
	go c.writePump()
}

// Unregister closes a socket.
func (h *Hub) Unregister(connID string) {
	h.mu.Lock()
	defer h.mu.Unlock()
	c, ok := h.clients[connID]
	if !ok {
		return
	}
	delete(h.clients, connID)
	close(c.send)
	_ = c.ws.Close()
}

// Broadcast sends an event to every socket in the party.
func (h *Hub) Broadcast(partyCode string, ev Event) {
	data, err := json.Marshal(ev)
	if err != nil {
		return
	}
	h.mu.RLock()
	defer h.mu.RUnlock()
	for _, c := range h.clients {
		if c.party != partyCode {
			continue
		}
		select {
		case c.send <- data:
		default:
		}
	}
}

func (c *client) writePump() {
	defer func() { _ = c.ws.Close() }()
	for msg := range c.send {
		if err := c.ws.WriteMessage(websocket.TextMessage, msg); err != nil {
			return
		}
	}
}