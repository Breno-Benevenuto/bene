// Package memory is the in-process store used by tests and the local server.
package memory

import (
	"context"
	"strings"
	"sync"
	"time"

	"github.com/Breno-Benevenuto/bene/internal/model"
	"github.com/Breno-Benevenuto/bene/internal/store"
)

type partyRec struct {
	party   model.Party
	members map[string]model.Member
	nicks   map[string]string
}

// Store keeps parties in memory.
type Store struct {
	mu          sync.Mutex
	parties     map[string]*partyRec
	created     map[string][]time.Time
	rates       map[string]rateWin
	usage       map[string]int
	connections map[string]model.Connection
}

type rateWin struct {
	window time.Time
	count  int
}

// New returns an empty store.
func New() *Store {
	return &Store{
		parties:     map[string]*partyRec{},
		created:     map[string][]time.Time{},
		rates:       map[string]rateWin{},
		usage:       map[string]int{},
		connections: map[string]model.Connection{},
	}
}

func (s *Store) Create(_ context.Context, party model.Party, host model.Member, maxPerDay int, dayStart time.Time) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if _, ok := s.parties[party.Code]; ok {
		return store.ErrExists
	}
	times := s.created[host.SessionID]
	kept := times[:0]
	for _, at := range times {
		if !at.Before(dayStart) {
			kept = append(kept, at)
		}
	}
	if len(kept) >= maxPerDay {
		s.created[host.SessionID] = kept
		return store.ErrQuota
	}
	kept = append(kept, party.CreatedAt)
	s.created[host.SessionID] = kept
	host.Role = model.RoleHost
	host.PartyCode = party.Code
	party.MemberCount = 1
	s.parties[party.Code] = &partyRec{
		party:   party,
		members: map[string]model.Member{host.SessionID: host},
		nicks:   map[string]string{nickKey(host.Nickname): host.SessionID},
	}
	return nil
}

func (s *Store) Join(_ context.Context, member model.Member, maxMembers int, now time.Time) (bool, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	rec, ok := s.parties[member.PartyCode]
	if !ok || !now.Before(rec.party.ExpiresAt) {
		return false, store.ErrNotFound
	}
	if existing, ok := rec.members[member.SessionID]; ok {
		member = existing
		return true, nil
	}
	if rec.party.MemberCount >= maxMembers {
		return false, store.ErrFull
	}
	key := nickKey(member.Nickname)
	if owner, ok := rec.nicks[key]; ok && owner != member.SessionID {
		return false, store.ErrNickTaken
	}
	member.Role = model.RoleMember
	rec.members[member.SessionID] = member
	rec.nicks[key] = member.SessionID
	rec.party.MemberCount++
	return false, nil
}

func (s *Store) Leave(_ context.Context, code, sessionID string) (store.LeaveOutcome, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	rec, ok := s.parties[code]
	if !ok {
		return store.LeaveOutcome{Missing: true}, nil
	}
	member, ok := rec.members[sessionID]
	if !ok {
		return store.LeaveOutcome{Missing: true}, nil
	}
	delete(rec.members, sessionID)
	delete(rec.nicks, nickKey(member.Nickname))
	rec.party.MemberCount--
	if rec.party.MemberCount <= 0 || (member.Role == model.RoleHost && len(rec.members) == 0) {
		s.dropConnections(code)
		delete(s.parties, code)
		return store.LeaveOutcome{Closed: true}, nil
	}
	if member.Role == model.RoleHost || rec.party.HostSessionID == sessionID {
		next := oldest(rec.members)
		next.Role = model.RoleHost
		rec.members[next.SessionID] = next
		rec.party.HostSessionID = next.SessionID
		return store.LeaveOutcome{NewHost: next.Nickname}, nil
	}
	return store.LeaveOutcome{}, nil
}

func (s *Store) Get(_ context.Context, code string, now time.Time) (model.Party, []model.Member, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	rec, ok := s.parties[code]
	if !ok || !now.Before(rec.party.ExpiresAt) {
		return model.Party{}, nil, store.ErrNotFound
	}
	out := make([]model.Member, 0, len(rec.members))
	for _, m := range rec.members {
		out = append(out, m)
	}
	return rec.party, out, nil
}

func (s *Store) AllowRate(_ context.Context, sessionID string, now time.Time, max int) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	window := now.UTC().Truncate(time.Minute)
	win := s.rates[sessionID]
	if !win.window.Equal(window) {
		win = rateWin{window: window}
	}
	if win.count >= max {
		s.rates[sessionID] = win
		return store.ErrRate
	}
	win.count++
	s.rates[sessionID] = win
	return nil
}

func (s *Store) ConsumeMonthly(_ context.Context, month string, max int, _ time.Time) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.usage[month] >= max {
		return store.ErrQuota
	}
	s.usage[month]++
	return nil
}

func (s *Store) PutConnection(_ context.Context, c model.Connection) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	for id, existing := range s.connections {
		if existing.PartyCode == c.PartyCode && existing.SessionID == c.SessionID && id != c.ConnID {
			delete(s.connections, id)
		}
	}
	s.connections[c.ConnID] = c
	return nil
}

func (s *Store) DeleteConnection(_ context.Context, connID string) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	delete(s.connections, connID)
	return nil
}

func (s *Store) FindConnection(_ context.Context, connID string) (model.Connection, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	c, ok := s.connections[connID]
	if !ok {
		return model.Connection{}, store.ErrNotFound
	}
	return c, nil
}

func (s *Store) ListConnections(_ context.Context, code string) ([]model.Connection, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	var out []model.Connection
	for _, c := range s.connections {
		if c.PartyCode == code {
			out = append(out, c)
		}
	}
	return out, nil
}

func (s *Store) dropConnections(code string) {
	for id, c := range s.connections {
		if c.PartyCode == code {
			delete(s.connections, id)
		}
	}
}

func oldest(members map[string]model.Member) model.Member {
	var best model.Member
	first := true
	for _, m := range members {
		if first || m.JoinedAt.Before(best.JoinedAt) || (m.JoinedAt.Equal(best.JoinedAt) && m.SessionID < best.SessionID) {
			best = m
			first = false
		}
	}
	return best
}

func nickKey(nickname string) string {
	return strings.ToLower(strings.Join(strings.Fields(nickname), " "))
}
