// Package store is the persistence contract. Memory and DynamoDB both implement it.
// The critical path uses key lookups and queries, never a table scan.
package store

import (
	"context"
	"errors"
	"time"

	"github.com/Breno-Benevenuto/bene/internal/model"
)

var (
	ErrNotFound  = errors.New("store: not found")
	ErrExists    = errors.New("store: exists")
	ErrFull      = errors.New("store: full")
	ErrNickTaken = errors.New("store: nickname taken")
	ErrRate      = errors.New("store: rate")
	ErrQuota     = errors.New("store: quota")
	ErrThrottled = errors.New("store: throttled")
)

// LeaveOutcome describes what Leave changed.
type LeaveOutcome struct {
	Missing bool
	Closed  bool
	NewHost string
}

// Store is safe for concurrent use.
type Store interface {
	Create(ctx context.Context, party model.Party, host model.Member, maxPerDay int, dayStart time.Time) error
	Join(ctx context.Context, member model.Member, maxMembers int, now time.Time) (already bool, err error)
	Leave(ctx context.Context, code, sessionID string) (LeaveOutcome, error)
	Get(ctx context.Context, code string, now time.Time) (model.Party, []model.Member, error)

	AllowRate(ctx context.Context, sessionID string, now time.Time, max int) error
	ConsumeMonthly(ctx context.Context, month string, max int, expiresAt time.Time) error

	PutConnection(ctx context.Context, c model.Connection) error
	DeleteConnection(ctx context.Context, connID string) error
	FindConnection(ctx context.Context, connID string) (model.Connection, error)
	ListConnections(ctx context.Context, code string) ([]model.Connection, error)
}
