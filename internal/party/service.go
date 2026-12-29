package party

import (
	"context"
	"errors"
	"log/slog"
	"strings"
	"time"
	"unicode"
	"unicode/utf8"

	"github.com/Breno-Benevenuto/bene/internal/limit"
	"github.com/Breno-Benevenuto/bene/internal/model"
	"github.com/Breno-Benevenuto/bene/internal/store"
)

var (
	ErrNotFound    = errors.New("party not found")
	ErrForbidden   = errors.New("forbidden")
	ErrFull        = errors.New("party full")
	ErrLimited     = errors.New("limited")
	ErrInvalid     = errors.New("invalid")
	ErrUnavailable = errors.New("unavailable")
	ErrNickTaken   = errors.New("nickname taken")
)

// View is the public party state. Session identifiers are omitted.
type View struct {
	Code      string       `json:"code"`
	YouAreHost bool        `json:"youAreHost"`
	Members   []MemberView `json:"members"`
}

// MemberView is what every participant may see.
type MemberView struct {
	Nickname string `json:"nickname"`
	Role     string `json:"role"`
	Self     bool   `json:"self"`
}

// Service applies party rules. The store enforces the same rules atomically.
type Service struct {
	Store  store.Store
	Limits limit.Set
	Now    func() time.Time
	Log    *slog.Logger
	Code   func() (string, error)
}

func (s *Service) now() time.Time {
	if s.Now != nil {
		return s.Now()
	}
	return time.Now().UTC()
}

func (s *Service) limits() limit.Set {
	out := limit.Default()
	if s.Limits.MaxMembers != 0 {
		out.MaxMembers = s.Limits.MaxMembers
	}
	if s.Limits.MaxPartiesPerDay != 0 {
		out.MaxPartiesPerDay = s.Limits.MaxPartiesPerDay
	}
	if s.Limits.MaxOpsPerMonth != 0 {
		out.MaxOpsPerMonth = s.Limits.MaxOpsPerMonth
	}
	if s.Limits.RatePerMinute != 0 {
		out.RatePerMinute = s.Limits.RatePerMinute
	}
	if s.Limits.PartyTTL != 0 {
		out.PartyTTL = s.Limits.PartyTTL
	}
	if s.Limits.MaxBodyBytes != 0 {
		out.MaxBodyBytes = s.Limits.MaxBodyBytes
	}
	if s.Limits.MaxNicknameRunes != 0 {
		out.MaxNicknameRunes = s.Limits.MaxNicknameRunes
	}
	if s.Limits.MaxQueryRunes != 0 {
		out.MaxQueryRunes = s.Limits.MaxQueryRunes
	}
	return out
}

func (s *Service) newCode() (string, error) {
	if s.Code != nil {
		return s.Code()
	}
	return Generate(CodeLength)
}

// Gate validates the session, applies the per-minute rate limit, and counts the operation.
func (s *Service) Gate(ctx context.Context, sessionID string) error {
	if !ValidSession(sessionID) {
		return ErrInvalid
	}
	now := s.now()
	if err := s.Store.AllowRate(ctx, sessionID, now, s.limits().RatePerMinute); err != nil {
		return mapStore(err)
	}
	monthEnd := time.Date(now.UTC().Year(), now.UTC().Month()+1, 2, 0, 0, 0, 0, time.UTC)
	if err := s.Store.ConsumeMonthly(ctx, now.UTC().Format("2006-01"), s.limits().MaxOpsPerMonth, monthEnd); err != nil {
		return mapStore(err)
	}
	return nil
}

// Create opens a party and makes the caller the host.
func (s *Service) Create(ctx context.Context, sessionID, nickname string) (View, error) {
	nickname, err := s.cleanNickname(nickname)
	if err != nil {
		return View{}, err
	}
	if err := s.Gate(ctx, sessionID); err != nil {
		return View{}, err
	}
	now := s.now()
	dayStart := time.Date(now.Year(), now.Month(), now.Day(), 0, 0, 0, 0, time.UTC)
	for attempt := 0; attempt < 8; attempt++ {
		code, err := s.newCode()
		if err != nil {
			return View{}, err
		}
		code = NormalizeCode(code)
		if !ValidCode(code) {
			return View{}, ErrInvalid
		}
		party := model.Party{
			Code:          code,
			HostSessionID: sessionID,
			CreatedAt:     now,
			ExpiresAt:     now.Add(s.limits().PartyTTL),
		}
		host := model.Member{
			PartyCode: code,
			SessionID: sessionID,
			Nickname:  nickname,
			Role:      model.RoleHost,
			JoinedAt:  now,
		}
		err = s.Store.Create(ctx, party, host, s.limits().MaxPartiesPerDay, dayStart)
		if errors.Is(err, store.ErrExists) {
			continue
		}
		if err != nil {
			return View{}, mapStore(err)
		}
		s.log("party.created", "code", code, "requestId", RequestID(ctx))
		return s.view(ctx, code, sessionID)
	}
	return View{}, ErrLimited
}

// Join adds a member or returns the current view when the session is already inside.
func (s *Service) Join(ctx context.Context, code, sessionID, nickname string) (View, error) {
	code = NormalizeCode(code)
	if !ValidCode(code) {
		return View{}, ErrInvalid
	}
	nickname, err := s.cleanNickname(nickname)
	if err != nil {
		return View{}, err
	}
	if err := s.Gate(ctx, sessionID); err != nil {
		return View{}, err
	}
	already, err := s.Store.Join(ctx, model.Member{
		PartyCode: code,
		SessionID: sessionID,
		Nickname:  nickname,
		JoinedAt:  s.now(),
	}, s.limits().MaxMembers, s.now())
	if err != nil {
		return View{}, mapStore(err)
	}
	if !already {
		s.log("party.joined", "code", code, "requestId", RequestID(ctx))
	}
	return s.view(ctx, code, sessionID)
}

// Leave removes the member. If the host leaves, the oldest remaining member becomes host.
func (s *Service) Leave(ctx context.Context, code, sessionID string) (store.LeaveOutcome, error) {
	code = NormalizeCode(code)
	if !ValidCode(code) {
		return store.LeaveOutcome{}, ErrInvalid
	}
	if err := s.Gate(ctx, sessionID); err != nil {
		return store.LeaveOutcome{}, err
	}
	out, err := s.Store.Leave(ctx, code, sessionID)
	if err != nil {
		return store.LeaveOutcome{}, mapStore(err)
	}
	s.log("party.left", "code", code, "closed", out.Closed, "requestId", RequestID(ctx))
	return out, nil
}

// Get returns the party visible to a member.
func (s *Service) Get(ctx context.Context, code, sessionID string) (View, error) {
	code = NormalizeCode(code)
	if !ValidCode(code) {
		return View{}, ErrInvalid
	}
	if err := s.Gate(ctx, sessionID); err != nil {
		return View{}, err
	}
	return s.view(ctx, code, sessionID)
}

// Control checks that only the host may drive playback. The player itself is phase 4.
func (s *Service) Control(ctx context.Context, code, sessionID, action string) error {
	code = NormalizeCode(code)
	if !ValidCode(code) || !validAction(action) {
		return ErrInvalid
	}
	if err := s.Gate(ctx, sessionID); err != nil {
		return err
	}
	view, err := s.view(ctx, code, sessionID)
	if err != nil {
		return err
	}
	if !view.YouAreHost {
		return ErrForbidden
	}
	s.log("playback.deferred", "code", code, "action", action, "requestId", RequestID(ctx))
	return nil
}

// Connect records a WebSocket for a current member. Closing it does not leave the party.
func (s *Service) Connect(ctx context.Context, code, sessionID, connID string) (View, error) {
	code = NormalizeCode(code)
	if !ValidCode(code) || connID == "" {
		return View{}, ErrInvalid
	}
	if err := s.Gate(ctx, sessionID); err != nil {
		return View{}, err
	}
	view, err := s.view(ctx, code, sessionID)
	if err != nil {
		return View{}, err
	}
	err = s.Store.PutConnection(ctx, model.Connection{
		PartyCode: code,
		ConnID:    connID,
		SessionID: sessionID,
		ExpiresAt: s.now().Add(s.limits().PartyTTL),
	})
	if err != nil {
		return View{}, mapStore(err)
	}
	return view, nil
}

// Disconnect drops a WebSocket record. The member stays in the party.
func (s *Service) Disconnect(ctx context.Context, connID string) error {
	if connID == "" {
		return nil
	}
	return s.Store.DeleteConnection(ctx, connID)
}

// PublicView returns member-visible state without a membership check. The API uses it after leave.
func (s *Service) PublicView(ctx context.Context, code string) (View, error) {
	code = NormalizeCode(code)
	partyRec, members, err := s.Store.Get(ctx, code, s.now())
	if err != nil {
		return View{}, mapStore(err)
	}
	out := make([]MemberView, 0, len(members))
	for _, m := range members {
		out = append(out, MemberView{Nickname: m.Nickname, Role: m.Role})
	}
	return View{Code: partyRec.Code, Members: out}, nil
}

func (s *Service) view(ctx context.Context, code, sessionID string) (View, error) {
	party, members, err := s.Store.Get(ctx, code, s.now())
	if err != nil {
		return View{}, mapStore(err)
	}
	found := false
	out := make([]MemberView, 0, len(members))
	for _, m := range members {
		self := m.SessionID == sessionID
		if self {
			found = true
		}
		out = append(out, MemberView{Nickname: m.Nickname, Role: m.Role, Self: self})
	}
	if !found {
		return View{}, ErrForbidden
	}
	return View{Code: party.Code, YouAreHost: party.HostSessionID == sessionID, Members: out}, nil
}

func (s *Service) cleanNickname(nickname string) (string, error) {
	nickname = strings.TrimSpace(nickname)
	if !ValidNickname(nickname, s.limits().MaxNicknameRunes) {
		return "", ErrInvalid
	}
	return nickname, nil
}

func (s *Service) log(msg string, args ...any) {
	if s.Log != nil {
		s.Log.Info(msg, args...)
	}
}

func mapStore(err error) error {
	switch {
	case errors.Is(err, store.ErrNotFound):
		return ErrNotFound
	case errors.Is(err, store.ErrFull):
		return ErrFull
	case errors.Is(err, store.ErrNickTaken):
		return ErrNickTaken
	case errors.Is(err, store.ErrRate), errors.Is(err, store.ErrQuota), errors.Is(err, store.ErrThrottled):
		return ErrLimited
	case errors.Is(err, store.ErrExists):
		return ErrLimited
	default:
		return err
	}
}

// ValidSession accepts the local session identifier.
func ValidSession(id string) bool {
	if len(id) < 16 || len(id) > 64 {
		return false
	}
	for _, r := range id {
		if (r < 'a' || r > 'z') && (r < 'A' || r > 'Z') && (r < '0' || r > '9') && r != '-' {
			return false
		}
	}
	return true
}

// ValidNickname checks length and allowed characters.
func ValidNickname(nickname string, maxRunes int) bool {
	n := utf8.RuneCountInString(nickname)
	if n < 2 || n > maxRunes {
		return false
	}
	for _, r := range nickname {
		if unicode.IsLetter(r) || unicode.IsDigit(r) || r == ' ' || r == '.' || r == '_' || r == '-' {
			continue
		}
		return false
	}
	return true
}

func validAction(action string) bool {
	switch action {
	case "play", "pause", "resume", "skip", "stop":
		return true
	default:
		return false
	}
}

type requestIDKey struct{}

// WithRequestID stores the correlation id.
func WithRequestID(ctx context.Context, id string) context.Context {
	return context.WithValue(ctx, requestIDKey{}, id)
}

// RequestID returns the correlation id, if any.
func RequestID(ctx context.Context) string {
	id, _ := ctx.Value(requestIDKey{}).(string)
	return id
}
