// Package limit holds the application ceilings used to stay inside a small AWS bill.
package limit

import "time"

// Set is the runtime configuration for abuse and cost controls.
type Set struct {
	MaxMembers       int
	MaxPartiesPerDay int
	MaxOpsPerMonth   int
	RatePerMinute    int
	PartyTTL         time.Duration
	MaxBodyBytes     int64
	MaxNicknameRunes int
	MaxQueryRunes    int
}

// Default is intentionally below the published API Gateway free-tier amounts.
// Those amounts are not available on every account. See docs/custos.md.
func Default() Set {
	return Set{
		MaxMembers:       8,
		MaxPartiesPerDay: 10,
		MaxOpsPerMonth:   200_000,
		RatePerMinute:    20,
		PartyTTL:         24 * time.Hour,
		MaxBodyBytes:     4096,
		MaxNicknameRunes: 24,
		MaxQueryRunes:    200,
	}
}
