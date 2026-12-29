// Package client talks to the BENE HTTP API.
package client

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strings"
	"time"

	"github.com/Breno-Benevenuto/bene/internal/party"
	"github.com/Breno-Benevenuto/bene/internal/provider"
)

// Client calls the backend. The backend validates every operation.
type Client struct {
	Base   string
	HTTP   *http.Client
	Session string
}

func (c *Client) http() *http.Client {
	if c.HTTP != nil {
		return c.HTTP
	}
	return &http.Client{Timeout: 15 * time.Second}
}

func (c *Client) do(ctx context.Context, method, path string, body any, out any) error {
	var reader io.Reader
	if body != nil {
		data, err := json.Marshal(body)
		if err != nil {
			return err
		}
		reader = bytes.NewReader(data)
	}
	req, err := http.NewRequestWithContext(ctx, method, strings.TrimRight(c.Base, "/")+path, reader)
	if err != nil {
		return err
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("X-Bene-Session", c.Session)
	r, err := c.http().Do(req)
	if err != nil {
		return err
	}
	defer r.Body.Close()
	payload, err := io.ReadAll(r.Body)
	if err != nil {
		return err
	}
	if r.StatusCode >= 400 {
		var eresp struct {
			Error   string `json:"error"`
			Code    string `json:"code"`
			Message string `json:"message"`
		}
		_ = json.Unmarshal(payload, &eresp)
		if eresp.Message != "" {
			return fmt.Errorf("%s: %s", eresp.Code, eresp.Message)
		}
		return fmt.Errorf("http %d: %s", r.StatusCode, string(payload))
	}
	if out == nil {
		return nil
	}
	return json.Unmarshal(payload, out)
}

// Create opens a party.
func (c *Client) Create(ctx context.Context, nickname string) (party.View, error) {
	var view party.View
	err := c.do(ctx, http.MethodPost, "/v1/parties", map[string]string{"nickname": nickname}, &view)
	return view, err
}

// Join enters a party.
func (c *Client) Join(ctx context.Context, code, nickname string) (party.View, error) {
	var view party.View
	err := c.do(ctx, http.MethodPost, "/v1/parties/"+code+"/join", map[string]string{"nickname": nickname}, &view)
	return view, err
}

// Leave exits the active party.
func (c *Client) Leave(ctx context.Context, code string) error {
	return c.do(ctx, http.MethodPost, "/v1/parties/"+code+"/leave", map[string]string{}, nil)
}

// Get fetches party state.
func (c *Client) Get(ctx context.Context, code string) (party.View, error) {
	var view party.View
	err := c.do(ctx, http.MethodGet, "/v1/parties/"+code, nil, &view)
	return view, err
}

// Control asks the host to drive playback. Phase 4 will make this live.
func (c *Client) Control(ctx context.Context, code, action string) error {
	return c.do(ctx, http.MethodPost, "/v1/parties/"+code+"/control/"+action, map[string]string{}, nil)
}

// Providers lists music providers and their limitations.
func (c *Client) Providers(ctx context.Context) ([]provider.Status, error) {
	var resp struct {
		Providers []provider.Status `json:"providers"`
	}
	err := c.do(ctx, http.MethodGet, "/v1/providers", nil, &resp)
	return resp.Providers, err
}