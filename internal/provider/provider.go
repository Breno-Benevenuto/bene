// Package provider describes music sources. Playback stays disabled until a source
// is authorized to deliver audio to this player. Search APIs are not treated as playback.
package provider

import (
	"context"
	"errors"
)

// ErrPlaybackDisabled is returned when a source may not feed the local player.
var ErrPlaybackDisabled = errors.New("playback disabled")

// ErrSearchUnavailable is returned when official search is not configured.
var ErrSearchUnavailable = errors.New("search unavailable")

// Track is catalog metadata. It is not an audio file.
type Track struct {
	ID       string `json:"id"`
	Title    string `json:"title"`
	Artist   string `json:"artist"`
	Provider string `json:"provider"`
}

// PlaybackSource is an authorized way to play a track. No source is enabled in phase 1.
type PlaybackSource struct {
	Kind string `json:"kind"`
	URL  string `json:"url"`
}

// MusicProvider is the extension point for later authorized sources.
type MusicProvider interface {
	Name() string
	Search(ctx context.Context, query string) ([]Track, error)
	GetTrack(ctx context.Context, id string) (*Track, error)
	GetPlaybackSource(ctx context.Context, track Track) (PlaybackSource, error)
	PlaybackEnabled() bool
	Limitation() string
}

// Status is the public description of one provider.
type Status struct {
	Name             string `json:"name"`
	PlaybackEnabled  bool   `json:"playbackEnabled"`
	SearchConfigured bool   `json:"searchConfigured"`
	Limitation       string `json:"limitation"`
}

type disabled struct {
	name       string
	limitation string
}

func (d disabled) Name() string { return d.name }
func (d disabled) Search(context.Context, string) ([]Track, error) {
	return nil, ErrSearchUnavailable
}
func (d disabled) GetTrack(context.Context, string) (*Track, error) {
	return nil, ErrSearchUnavailable
}
func (d disabled) GetPlaybackSource(context.Context, Track) (PlaybackSource, error) {
	return PlaybackSource{}, ErrPlaybackDisabled
}
func (d disabled) PlaybackEnabled() bool { return false }
func (d disabled) Limitation() string    { return d.limitation }

// Registry holds providers that can be added later without changing the player core.
type Registry struct {
	items []MusicProvider
}

// Default returns Spotify and YouTube as disabled. Neither may supply audio to the terminal player.
func Default() *Registry {
	return &Registry{items: []MusicProvider{
		disabled{
			name: "spotify",
			limitation: "A Web API do Spotify não entrega áudio para um player externo. O Web Playback SDK toca só no navegador e exige Premium. Reprodução desabilitada. A pesquisa oficial ainda não está configurada.",
		},
		disabled{
			name: "youtube",
			limitation: "As políticas da API do YouTube proíbem baixar, guardar ou separar o áudio. Reprodução desabilitada. A pesquisa oficial ainda não está configurada.",
		},
	}}
}

// List returns provider status. It does not call external APIs.
func (r *Registry) List() []Status {
	out := make([]Status, 0, len(r.items))
	for _, item := range r.items {
		out = append(out, Status{
			Name:             item.Name(),
			PlaybackEnabled:  item.PlaybackEnabled(),
			SearchConfigured: false,
			Limitation:       item.Limitation(),
		})
	}
	return out
}

// PlaybackReady reports whether any provider may supply audio.
func (r *Registry) PlaybackReady() bool {
	for _, item := range r.items {
		if item.PlaybackEnabled() {
			return true
		}
	}
	return false
}
