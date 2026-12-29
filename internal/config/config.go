// Package config loads local CLI state on disk.
package config

import (
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
)

// File is the persisted CLI session.
type File struct {
	APIBaseURL string `json:"apiBaseUrl"`
	SessionID  string `json:"sessionId"`
	Nickname   string `json:"nickname"`
	PartyCode  string `json:"partyCode,omitempty"`
}

func dir() (string, error) {
	base, err := os.UserConfigDir()
	if err != nil {
		return "", err
	}
	return filepath.Join(base, "bene"), nil
}

func path() (string, error) {
	d, err := dir()
	if err != nil {
		return "", err
	}
	return filepath.Join(d, "config.json"), nil
}

// Load reads config.json. Missing file is not an error.
func Load() (File, error) {
	p, err := path()
	if err != nil {
		return File{}, err
	}
	data, err := os.ReadFile(p)
	if errors.Is(err, os.ErrNotExist) {
		return File{APIBaseURL: "http://127.0.0.1:8787"}, nil
	}
	if err != nil {
		return File{}, err
	}
	var f File
	if err := json.Unmarshal(data, &f); err != nil {
		return File{}, err
	}
	if f.APIBaseURL == "" {
		f.APIBaseURL = "http://127.0.0.1:8787"
	}
	return f, nil
}

// Save writes config.json.
func Save(f File) error {
	p, err := path()
	if err != nil {
		return err
	}
	d := filepath.Dir(p)
	if err := os.MkdirAll(d, 0o700); err != nil {
		return err
	}
	data, err := json.MarshalIndent(f, "", "  ")
	if err != nil {
		return err
	}
	return os.WriteFile(p, data, 0o600)
}