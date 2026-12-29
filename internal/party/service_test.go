package party

import (
	"context"
	"sync"
	"testing"
	"time"

	"github.com/Breno-Benevenuto/bene/internal/limit"
	"github.com/Breno-Benevenuto/bene/internal/store/memory"
)

func TestConcurrentJoin(t *testing.T) {
	mem := memory.New()
	svc := &Service{
		Store: mem,
		Limits: limit.Set{
			MaxMembers:       8,
			MaxPartiesPerDay: 100,
			MaxOpsPerMonth:   1_000_000,
			RatePerMinute:    1000,
			PartyTTL:         time.Hour,
		},
		Code: func() (string, error) { return "ABCDE", nil },
		Now:  func() time.Time { return time.Date(2026, 1, 1, 12, 0, 0, 0, time.UTC) },
	}
	ctx := context.Background()
	host := "aaaaaaaaaaaaaaaa"
	_, err := svc.Create(ctx, host, "Host")
	if err != nil {
		t.Fatal(err)
	}
	var wg sync.WaitGroup
	errs := make(chan error, 7)
	for i := 0; i < 7; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			sid := "bbbbbbbbbbbb" + string(rune('a'+i)) + "sess"
			_, err := svc.Join(ctx, "ABCDE", sid, "User"+string(rune('A'+i)))
			errs <- err
		}(i)
	}
	wg.Wait()
	close(errs)
	for err := range errs {
		if err != nil {
			t.Fatal(err)
		}
	}
	_, err = svc.Join(ctx, "ABCDE", "cccccccccccccccc", "Extra")
	if err != ErrFull {
		t.Fatalf("want full got %v", err)
	}
}

func TestHostTransferOnLeave(t *testing.T) {
	mem := memory.New()
	svc := &Service{
		Store:  mem,
		Limits: limit.Default(),
		Code:   func() (string, error) { return "ABCDE", nil },
		Now:    func() time.Time { return time.Date(2026, 1, 1, 12, 0, 0, 0, time.UTC) },
	}
	ctx := context.Background()
	now := svc.now()
	host := "aaaaaaaaaaaaaaaa"
	member := "bbbbbbbbbbbbbbbb"
	_, err := svc.Create(ctx, host, "Host")
	if err != nil {
		t.Fatal(err)
	}
	time.Sleep(2 * time.Millisecond)
	_, err = svc.Join(ctx, "ABCDE", member, "Member")
	if err != nil {
		t.Fatal(err)
	}
	_ = now
	out, err := svc.Leave(ctx, "ABCDE", host)
	if err != nil {
		t.Fatal(err)
	}
	if out.NewHost != "Member" {
		t.Fatalf("new host %q", out.NewHost)
	}
	view, err := svc.Get(ctx, "ABCDE", member)
	if err != nil {
		t.Fatal(err)
	}
	if !view.YouAreHost {
		t.Fatal("member should be host")
	}
}