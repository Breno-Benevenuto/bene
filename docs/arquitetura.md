# Decisões de arquitetura — fase 1

## Backend

- **Produção prevista:** API Gateway (HTTP + WebSocket) → Lambda → DynamoDB.
- **Desenvolvimento:** `bened` em Go com store em memória e o mesmo contrato HTTP/WebSocket.

Toda validação (código de party, rate limit, permissão de host, tamanho de payload) acontece no servidor. O CLI não é fonte de verdade.

## Identidade

- Cada instalação do CLI guarda um `sessionId` local em `%AppData%/bene/config.json` (ou equivalente).
- O backend associa nickname e papel (host/membro) à sessão por party.
- WebSocket usa o mesmo `sessionId` + `connId` para reconexão futura (fase 2+).

## Fontes musicais

| Provider | Pesquisa (fase 3) | Reprodução no player terminal |
| --- | --- | --- |
| Spotify | API oficial, escopo limitado; Development Mode restrito | **Desabilitada** — Web Playback SDK é browser + Premium; sem download de áudio |
| YouTube | Metadados via API quando configurado | **Desabilitada** — políticas proíbem download/separação de áudio |
| Catálogos abertos / licenciados | A implementar | Única via viável para fase 4 |

Interface `MusicProvider` em `internal/provider` permite adicionar fontes sem alterar o núcleo.

## Permissões (v1)

- Host: play, pause, resume, skip, stop (fase 4)
- Todos: adicionar música (fase 3), ver fila e membros
- Volume: apenas local (fase 4)

## Conflitos conhecidos

1. **Sincronização de áudio** exige relógio e estado de play compartilhado; o player local ainda não existe.
2. **WebSocket + Lambda** impõe connection-minutes mesmo com pouco tráfego — limites de participantes são obrigatórios.
3. **Spotify/YouTube como única fonte** é inviável para o modelo “áudio no terminal”; o produto precisa de fonte autorizada explícita.