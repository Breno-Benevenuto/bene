package api

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.com/Breno-Benevenuto/bene/internal/limit"
	"github.com/Breno-Benevenuto/bene/internal/party"
	"github.com/Breno-Benevenuto/bene/internal/provider"
	"github.com/Breno-Benevenuto/bene/internal/realtime"
	"github.com/Breno-Benevenuto/bene/internal/store/memory"
)

func TestCreateJoinHTTP(t *testing.T) {
	srv := &Server{
		Parties: &party.Service{
			Store:  memory.New(),
			Limits: limit.Default(),
			Code:   func() (string, error) { return "ABCDE", nil },
		},
		Providers: provider.Default(),
		Hub:       realtime.New(),
	}
	ts := httptest.NewServer(srv.Handler())
	defer ts.Close()

	host := "aaaaaaaaaaaaaaaa"
	body, _ := json.Marshal(map[string]string{"nickname": "Host"})
	req, _ := http.NewRequest(http.MethodPost, ts.URL+"/v1/parties", bytes.NewReader(body))
	req.Header.Set("X-Bene-Session", host)
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	if resp.StatusCode != http.StatusCreated {
		t.Fatalf("status %d", resp.StatusCode)
	}
	_ = resp.Body.Close()

	member := "bbbbbbbbbbbbbbbb"
	body, _ = json.Marshal(map[string]string{"nickname": "Guest"})
	req, _ = http.NewRequest(http.MethodPost, ts.URL+"/v1/parties/ABCDE/join", bytes.NewReader(body))
	req.Header.Set("X-Bene-Session", member)
	resp, err = http.DefaultClient.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	if resp.StatusCode != http.StatusOK {
		t.Fatalf("join status %d", resp.StatusCode)
	}
	_ = resp.Body.Close()

	req, _ = http.NewRequest(http.MethodPost, ts.URL+"/v1/parties/ABCDE/control/play", nil)
	req.Header.Set("X-Bene-Session", member)
	resp, err = http.DefaultClient.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	if resp.StatusCode != http.StatusForbidden {
		t.Fatalf("want forbidden got %d", resp.StatusCode)
	}
	_ = resp.Body.Close()
}