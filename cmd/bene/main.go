// Command bene is the BENE CLI.
package main

import (
	"context"
	"fmt"
	"os"
	"strings"

	"github.com/Breno-Benevenuto/bene/internal/client"
	"github.com/Breno-Benevenuto/bene/internal/config"
	"github.com/Breno-Benevenuto/bene/internal/id"
	"github.com/Breno-Benevenuto/bene/internal/party"
	"github.com/spf13/cobra"
)

func main() {
	if err := newRoot().Execute(); err != nil {
		os.Exit(1)
	}
}

func newRoot() *cobra.Command {
	root := &cobra.Command{
		Use:   "bene",
		Short: "Parties musicais no terminal",
	}
	root.PersistentFlags().String("api", "", "URL base da API (padrão: config ou http://127.0.0.1:8787)")
	root.AddCommand(cmdConfig(), cmdCreate(), cmdJoin(), cmdLeave(), cmdMembers(), cmdStatus(), cmdPlay(), cmdPause(), cmdResume(), cmdSkip(), cmdProviders(), cmdSearch())
	return root
}

func load(cmd *cobra.Command) (config.File, *client.Client, error) {
	cfg, err := config.Load()
	if err != nil {
		return cfg, nil, err
	}
	if v, _ := cmd.Flags().GetString("api"); v != "" {
		cfg.APIBaseURL = v
	}
	if cfg.SessionID == "" {
		cfg.SessionID, err = id.New()
		if err != nil {
			return cfg, nil, err
		}
		if err := config.Save(cfg); err != nil {
			return cfg, nil, err
		}
	}
	return cfg, &client.Client{Base: cfg.APIBaseURL, Session: cfg.SessionID}, nil
}

func needNickname(cfg config.File, args []string) (string, error) {
	if len(args) > 0 && strings.TrimSpace(args[0]) != "" {
		return strings.TrimSpace(args[0]), nil
	}
	if n := strings.TrimSpace(cfg.Nickname); n != "" {
		return n, nil
	}
	return "", fmt.Errorf("defina um nickname: bene config nickname <nome> ou passe como argumento")
}

func cmdConfig() *cobra.Command {
	cmd := &cobra.Command{Use: "config", Short: "Configuração local do CLI"}
	cmd.AddCommand(&cobra.Command{
		Use:   "nickname <nome>",
		Short: "Define o nickname padrão",
		Args:  cobra.ExactArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			cfg, _, err := load(cmd)
			if err != nil {
				return err
			}
			nick := strings.TrimSpace(args[0])
			if !party.ValidNickname(nick, 24) {
				return fmt.Errorf("nickname inválido")
			}
			cfg.Nickname = nick
			return config.Save(cfg)
		},
	})
	return cmd
}

func cmdCreate() *cobra.Command {
	return &cobra.Command{
		Use:   "create [nickname]",
		Short: "Cria uma party e exibe o codigo de convite",
		Args:  cobra.MaximumNArgs(1),
		RunE: func(cmd *cobra.Command, args []string) error {
			cfg, c, err := load(cmd)
			if err != nil {
				return err
			}
			nick, err := needNickname(cfg, args)
			if err != nil {
				return err
			}
			view, err := c.Create(cmd.Context(), nick)
			if err != nil {
				return err
			}
			cfg.Nickname = nick
			cfg.PartyCode = view.Code
			_ = config.Save(cfg)
			fmt.Printf("Party criada: %s\nCodigo: %s\n", view.Code, view.Code)
			if view.YouAreHost {
				fmt.Println("Voce e o host.")
			}
			return nil
		},
	}
}

func cmdJoin() *cobra.Command {
	return &cobra.Command{
		Use:   "join <codigo> [nickname]",
		Short: "Entra em uma party",
		Args:  cobra.RangeArgs(1, 2),
		RunE: func(cmd *cobra.Command, args []string) error {
			cfg, c, err := load(cmd)
			if err != nil {
				return err
			}
			code := party.NormalizeCode(args[0])
			var nickArgs []string
			if len(args) > 1 {
				nickArgs = []string{args[1]}
			}
			nick, err := needNickname(cfg, nickArgs)
			if err != nil {
				return err
			}
			view, err := c.Join(cmd.Context(), code, nick)
			if err != nil {
				return err
			}
			cfg.Nickname = nick
			cfg.PartyCode = view.Code
			_ = config.Save(cfg)
			fmt.Printf("Entrou na party %s como %s\n", view.Code, nick)
			return printMembers(view)
		},
	}
}

func cmdLeave() *cobra.Command {
	return &cobra.Command{
		Use:   "leave",
		Short: "Sai da party atual",
		RunE: func(cmd *cobra.Command, _ []string) error {
			cfg, c, err := load(cmd)
			if err != nil {
				return err
			}
			if cfg.PartyCode == "" {
				return fmt.Errorf("nenhuma party ativa no config local")
			}
			if err := c.Leave(cmd.Context(), cfg.PartyCode); err != nil {
				return err
			}
			fmt.Println("Saiu da party.")
			cfg.PartyCode = ""
			return config.Save(cfg)
		},
	}
}

func cmdMembers() *cobra.Command {
	return &cobra.Command{
		Use:   "members",
		Short: "Lista participantes da party atual",
		RunE: func(cmd *cobra.Command, _ []string) error {
			cfg, c, err := load(cmd)
			if err != nil {
				return err
			}
			if cfg.PartyCode == "" {
				return fmt.Errorf("entre em uma party primeiro")
			}
			view, err := c.Get(cmd.Context(), cfg.PartyCode)
			if err != nil {
				return err
			}
			return printMembers(view)
		},
	}
}

func cmdStatus() *cobra.Command {
	return &cobra.Command{
		Use:   "status",
		Short: "Mostra party, papel e API configurada",
		RunE: func(cmd *cobra.Command, _ []string) error {
			cfg, c, err := load(cmd)
			if err != nil {
				return err
			}
			fmt.Printf("API: %s\nNickname: %s\n", cfg.APIBaseURL, cfg.Nickname)
			if cfg.PartyCode == "" {
				fmt.Println("Party: (nenhuma)")
				return nil
			}
			view, err := c.Get(context.Background(), cfg.PartyCode)
			if err != nil {
				return err
			}
			fmt.Printf("Party: %s\nHost: %v\n", view.Code, view.YouAreHost)
			providers, _ := c.Providers(cmd.Context())
			if len(providers) > 0 {
				fmt.Println("Fontes: reprodução ainda indisponível (fase 4).")
			}
			return nil
		},
	}
}

func playback(action string) *cobra.Command {
	return &cobra.Command{
		Use:   action,
		Short: "Controle de reprodução (somente host; fase 4)",
		RunE: func(cmd *cobra.Command, _ []string) error {
			cfg, c, err := load(cmd)
			if err != nil {
				return err
			}
			if cfg.PartyCode == "" {
				return fmt.Errorf("entre em uma party primeiro")
			}
			return c.Control(cmd.Context(), cfg.PartyCode, action)
		},
	}
}

func cmdPlay() *cobra.Command  { return playback("play") }
func cmdPause() *cobra.Command { return playback("pause") }
func cmdResume() *cobra.Command {
	return playback("resume")
}
func cmdSkip() *cobra.Command { return playback("skip") }

func cmdProviders() *cobra.Command {
	return &cobra.Command{
		Use:   "providers",
		Short: "Mostra limitações das fontes de áudio",
		RunE: func(cmd *cobra.Command, _ []string) error {
			_, c, err := load(cmd)
			if err != nil {
				return err
			}
			items, err := c.Providers(cmd.Context())
			if err != nil {
				return err
			}
			for _, p := range items {
				fmt.Printf("- %s: playback=%v\n  %s\n", p.Name, p.PlaybackEnabled, p.Limitation)
			}
			return nil
		},
	}
}

func cmdSearch() *cobra.Command {
	return &cobra.Command{
		Use:   "search <query>",
		Short: "Busca músicas (providers ainda não configurados)",
		Args:  cobra.MinimumNArgs(1),
		RunE: func(cmd *cobra.Command, _ []string) error {
			_, c, err := load(cmd)
			if err != nil {
				return err
			}
			_, err = c.Providers(cmd.Context())
			if err != nil {
				return err
			}
			fmt.Println("Busca ainda não configurada. Spotify e YouTube ficam desabilitados para reprodução até uma fonte autorizada.")
			return nil
		},
	}
}

func printMembers(view party.View) error {
	for _, m := range view.Members {
		tag := ""
		if m.Self {
			tag = " (voce)"
		}
		fmt.Printf("- %s [%s]%s\n", m.Nickname, m.Role, tag)
	}
	return nil
}