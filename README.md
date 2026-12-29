# BENE

CLI multiplataforma para parties musicais. Participantes entram com um código de convite, montam uma fila coletiva e reproduzem conteúdo autorizado no próprio computador, com sincronização entre os clientes.

A infraestrutura prevista é Amazon API Gateway (HTTP e WebSocket), AWS Lambda e Amazon DynamoDB. Usuários do CLI não mantêm servidor.

## Estado

Repositório iniciado do zero. A especificação recebida está em [docs/especificacao.md](docs/especificacao.md). Nenhum código de aplicação foi escrito ainda.

A meta de custo é permanecer dentro das franquias gratuitas aplicáveis da AWS sempre que possível. Essa meta depende de preços, cotas e elegibilidade da conta, e não é uma garantia.

## Fases

1. Fundação — estrutura, Go, CLI, infraestrutura como código e comunicação HTTP/WebSocket.
2. Parties — salas, códigos, entrada, saída e permissões.
3. Fila — busca, providers e sincronização.
4. Player — reprodução local de fontes autorizadas e controles.
5. TUI — interface interativa no terminal.
6. Estabilização — testes, carga, erros, consumo, documentação e binários.

Cada fase é implementada e testada antes da seguinte. Antes do código da fase 1, a viabilidade da arquitetura, os preços e cotas da AWS, as bibliotecas Go e as restrições de reprodução precisam ser verificados em fontes oficiais.
