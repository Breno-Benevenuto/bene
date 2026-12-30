# Especificação BENE

> **Nota (dez/2025):** implementação atual prioriza **`bene-server` + stream HTTP + CLI fino** (LAN/VPN). Seções que citam **AWS Lambda / API Gateway / DynamoDB** descrevem o protótipo legado removido do repositório; veja `docs/arquitetura.md` e `docs/desenvolvimento-local.md` para o modelo vigente.

Texto recebido para versionamento. O trecho começa no meio da lista de controles de reprodução; as seções anteriores não vieram nesta mensagem.

## Controles de reprodução (trecho inicial)

- Resume.
- Stop.
- Skip.
- Controle de volume individual.
- Consulta de posição.
- Consulta de duração.
- Carregamento da próxima faixa.

O volume deverá ser independente em cada computador.

## Fontes de áudio

Criar uma arquitetura extensível de providers.

Interface conceitual:

```go
type MusicProvider interface {
    Search(query string) ([]Track, error)
    GetTrack(id string) (*Track, error)
    GetPlaybackSource(track Track) (PlaybackSource, error)
}
```

Avaliar integrações com:

- YouTube.
- Spotify.
- Fontes abertas e catálogos com autorização de reprodução.

**Política de reprodução (decisão do produto — v2):**

- **Produção:** metadados e fila no **Supabase (Postgres)**; **playback centralizado** na **Oracle Cloud** (yt-dlp + ffmpeg na VM, stream HTTP único por party). CLIs **escutam o stream**, não baixam mp3 para disco.
- **Desenvolvimento:** `bene-server` local + `MemoryStore`; player local legado até o encoder na Oracle estar pronto.
- **Spotify/Apple links (futuro):** apenas metadados (API oficial) + *mirroring* para fonte reproduzível (mesmo padrão Lavalink/LavaSrc), sem stream direto do Spotify.
- Não contornar DRM. Não usar AWS para hospedar áudio; estado na Supabase, áudio em trânsito via stream da Oracle (uso pessoal/festa).

**Restrições operacionais:**

- **Servidor Oracle:** yt-dlp e ffmpeg no PATH da VM.
- **CLI:** ffmpeg/ffplay (ou player equivalente) para consumir a URL de stream.
- Uso pessoal/festa; termos das plataformas são responsabilidade de quem opera o servidor.

A arquitetura deverá permitir adicionar fontes autorizadas sem modificar o núcleo do player.

## 6. Gerenciamento de parties

### Criar party

Comando:

```bash
bene create
```

O sistema deverá:

- Criar uma party.
- Gerar código único.
- Definir o criador como host.
- Registrar sessão HTTP (`X-Bene-Session`).
- Inicializar a fila (fase 3).
- Exibir o código de convite.

### Entrar em party

Comando:

```bash
bene join X7K92
```

Caso o usuário ainda não tenha nickname configurado, solicitar um.

Após a entrada:

- Validar o código.
- Registrar o participante.
- Resposta HTTP com o estado atual da party.
- **v2:** play/pause/posição sincronizados via estado no Postgres + **Supabase Realtime** (opcional) e **um stream HTTP** comum; ver `docs/arquitetura.md`.

### Sair

```bash
bene leave
```

Ao sair:

- Encerrar a conexão.
- Remover o participante da sessão ativa.
- Atualizar a presença dos demais.

Caso o host saia, transferir a responsabilidade conforme uma política definida ou encerrar a party de acordo com a configuração.

## 7. Permissões e controles

Na primeira versão:

- Somente o host controla play, pause e skip.
- Todos os participantes podem adicionar músicas.
- Todos podem visualizar a fila.
- Todos podem visualizar os participantes.
- O volume é individual.

Preparar a arquitetura para permissões configuráveis futuramente.

## 8. Fila musical

A fila deverá utilizar inicialmente o modelo FIFO.

Funcionalidades:

- Adicionar música.
- Remover música, conforme permissões.
- Consultar fila.
- Visualizar posição.
- Identificar quem adicionou cada música.
- Avançar automaticamente ao terminar uma faixa.

Preparar suporte futuro para votação e reorganização da fila.

## 9. Interface CLI

O BENE deverá oferecer dois modos de utilização.

### Command Mode

Exemplos:

```bash
bene create
bene join X7K92
bene leave
bene add "Daft Punk - One More Time"
bene search "Tame Impala"
bene queue
bene members
bene play
bene pause
bene resume
bene skip
bene volume 70
bene status
```

Os comandos deverão funcionar individualmente e apresentar respostas claras.

### Interactive Mode (TUI)

Ao entrar em uma party, oferecer uma interface interativa contendo:

- Nome da party.
- Código de convite.
- Música atual.
- Artista.
- Progresso da reprodução.
- Fila.
- Participantes.
- Estado de conexão.
- Volume local.

Atualizar os componentes em tempo real através dos eventos recebidos.

A interface deverá funcionar em terminais convencionais dos três sistemas operacionais.

## 10. Segurança

Implementar:

- Validação de códigos de party.
- Proteção contra abuso de comandos.
- Rate limiting.
- Validação de payloads.
- Controle de permissões no backend.
- Proteção contra usuários duplicados.
- Identificação de sessões.
- Reconexão segura.
- Proteção contra manipulação de estado.

Nunca confiar exclusivamente nas validações realizadas pelo CLI.

O backend deverá validar todas as operações.

## 11. Requisitos de custo e limites da AWS

O projeto deverá priorizar o menor custo possível e buscar operar dentro das franquias gratuitas aplicáveis da AWS. Não assumir que o uso será gratuito apenas por ter menos de 1.000 requisições por dia.

Antes de implementar ou publicar a infraestrutura, o agente deverá:

- Consultar a página oficial de preços de API Gateway HTTP/REST e WebSocket.
- Consultar as condições vigentes do AWS Free Tier para Lambda e DynamoDB, considerando a idade e elegibilidade da conta.
- Considerar mensagens WebSocket e connection-minutes, não apenas chamadas HTTP.
- Estimar invocações, duração e memória das Lambdas.
- Estimar leituras, gravações, armazenamento e tráfego do DynamoDB.
- Considerar custos de CloudWatch Logs, transferência de dados e demais itens incidentais.
- Informar claramente quais limites são mensais, quais dependem da elegibilidade da conta e quais podem gerar cobrança.
- Apresentar uma estimativa conservadora para o cenário esperado e um cenário de pico.

Implementar:

- Limites de participantes por party.
- Limites de criação de parties.
- Throttling e rate limiting.
- Limites de mensagens e conexões por usuário/party.
- TTL para dados temporários quando adequado.
- Consultas eficientes no DynamoDB, evitando `Scan` no caminho crítico.
- Monitoramento de consumo e alertas de orçamento.
- Tratamento controlado de throttling e limites excedidos.

Caso os limites configurados sejam atingidos, o sistema deverá recusar novas operações de maneira controlada. Não contratar automaticamente planos pagos. Não depender de créditos promocionais temporários como premissa de funcionamento.

A meta de custo deve ser tratada como objetivo sujeito à validação de preços e cotas, nunca como garantia automática.

## 12. Observabilidade

Implementar logs estruturados para:

- Criação de parties.
- Entradas e saídas.
- Eventos de reprodução.
- Erros de providers.
- Problemas de sincronização.
- Reconexões.
- Falhas do player.

Criar identificadores de correlação para acompanhar uma operação entre CLI e backend.

Evitar armazenar informações pessoais desnecessárias.

## 13. Testes

Criar testes para:

- Criação de parties.
- Entrada simultânea de participantes.
- Atualização de filas.
- Sincronização de estado.
- Reconexão.
- Controle de permissões.
- Reprodução local.
- Compatibilidade de áudio.
- Comandos HTTP e atualização de “música atual” no fim da faixa.
- Comportamento diante de falhas de rede.

Testar Windows, Linux e macOS.

Criar testes de carga para verificar quantos participantes simultâneos podem ser suportados dentro das cotas gratuitas.

## 14. Estratégia de desenvolvimento

Não implementar tudo de uma vez.

Seguir as seguintes fases:

**Fase 1 — Fundação**

- Criar estrutura do repositório.
- Configurar Go.
- Implementar CLI.
- Definir infraestrutura AWS como código.
- Criar API Gateway HTTP.
- Criar função Lambda HTTP.
- Configurar tabelas e índices do DynamoDB.
- Estabelecer comunicação HTTPS.

**Fase 2 — Parties**

- Criar salas.
- Gerar códigos.
- Entrar e sair.
- Gerenciar participantes.
- Implementar permissões.

**Fase 3 — Fila**

- Implementar busca de músicas.
- Criar providers.
- Adicionar e remover músicas.
- Sincronizar filas.

**Fase 4 — Player**

- Implementar reprodução local.
- Integrar fontes autorizadas.
- Implementar controles.
- Sincronizar reprodução entre clientes.

**Fase 5 — TUI**

- Desenvolver interface interativa.
- Atualizações em tempo real.
- Exibição da fila e participantes.
- Controles de reprodução.

**Fase 6 — Estabilização**

- Testes multiplataforma.
- Testes de carga.
- Tratamento de erros.
- Otimização de consumo.
- Documentação.
- Distribuição dos binários.

## 15. Diretrizes para o agente de desenvolvimento

Antes de escrever código:

1. Analise a viabilidade técnica da arquitetura AWS API Gateway → Lambda → DynamoDB.
2. Identifique limitações, cotas e custos dos planos gratuitos e das ofertas vigentes da AWS.
3. Verifique a compatibilidade das bibliotecas Go escolhidas.
4. Identifique restrições de reprodução das fontes musicais.
5. Apresente eventuais conflitos arquiteturais.
6. Proponha soluções antes de implementar.

Não invente funcionalidades de APIs.

Não implemente integrações baseadas em métodos não autorizados.

Não introduza dependências desnecessárias.

Priorize simplicidade, modularidade, baixo consumo e facilidade de manutenção.

Documente decisões arquiteturais relevantes.

Implemente uma fase por vez, apresentando os resultados e testes antes de avançar.

## Resultado esperado

Um aplicativo chamado BENE, distribuído como CLI multiplataforma, que permita criar parties musicais, compartilhar códigos de convite, adicionar músicas a uma fila coletiva e reproduzir conteúdo autorizado diretamente no terminal, com sincronização entre os participantes.

A infraestrutura utiliza Amazon API Gateway **HTTP** → AWS Lambda → Amazon DynamoDB (sem WebSocket). Os usuários não precisarão configurar ou manter servidores.

**Meta de custo: R$ 0,00 sempre que possível, respeitando as franquias gratuitas aplicáveis. Essa meta deverá ser validada com os preços e limites oficiais da AWS; não deve ser apresentada como garantia sem cálculo de consumo.**
