// Package model holds the party records shared by the service and stores.
package model

import "time"

const (
	RoleHost   = "host"
	RoleMember = "member"
)

// Party is one listening room. Volume is not stored here: each computer keeps its own.
type Party struct {
	Code          string
	HostSessionID string
	CreatedAt     time.Time
	ExpiresAt     time.Time
	MemberCount   int
}

// Member is a participant. SessionID stays on the server and is not returned to other clients.
type Member struct {
	PartyCode string
	SessionID string
	Nickname  string
	Role      string
	JoinedAt  time.Time
}

// Connection is a live WebSocket. Disconnecting it does not remove the member.
type Connection struct {
	PartyCode string
	ConnID    string
	SessionID string
	ExpiresAt time.Time
}
