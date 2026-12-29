# Custos de infraestrutura

## Alvo v2 (Oracle + Supabase)

| Serviço | Plano típico | Observação |
| --- | --- | --- |
| Oracle Cloud VM (ARM Always Free) | US$ 0 | Compute + egress com cota; **stream de áudio** consome banda |
| Supabase | Free → Pro | Postgres + Realtime; festas pequenas costumam caber no free |
| Cloudflare Tunnel | Free (opcional) | HTTPS sem domínio próprio |

**Não é garantia de R$ 0** com muitos ouvintes simultâneos ou VM ligada 24/7 fora do Always Free. Monitorar billing na Oracle e limites do Supabase.

O stack **AWS abaixo** é **legado** — destruir com `terraform destroy` em `infra/terraform` quando migrar.

---

# Estimativa de custo AWS (legado — referência oficial)

Esta nota valida a meta de custo do BENE com páginas oficiais da AWS em dezembro de 2026. **Não é garantia de R$ 0,00** — depende da elegibilidade da conta, da região e do uso real.

Fontes:

- [Amazon API Gateway Pricing](https://aws.amazon.com/api-gateway/pricing/)
- [AWS Lambda Pricing](https://aws.amazon.com/lambda/pricing/)
- [Amazon DynamoDB Pricing](https://aws.amazon.com/dynamodb/pricing/)
- [Amazon CloudWatch Pricing](https://aws.amazon.com/cloudwatch/pricing/)

## O que é mensal e recorrente vs promocional

| Item | Tipo |
| --- | --- |
| Lambda: 1M requisições + 400.000 GB-s/mês | Always Free (sem prazo, em contas elegíveis) |
| DynamoDB: 25 WCU / 25 RCU / 25 GB | Always Free |
| CloudWatch Logs: 5 GB ingestão/arquivo/consulta | Always Free |
| API Gateway HTTP: 1M requisições/mês | **12 meses** para clientes novos (não é Always Free) |
| Créditos até US$ 200 (contas após 15/07/2025) | Até 6–12 meses conforme plano |

Contas em Organization podem perder benefícios do Free Tier promocional ([AWS re:Post](https://repost.aws/knowledge-center/aws-free-tier-account-start-expire)).

## Tarifas relevantes (exemplo US East, pós-free-tier)

- HTTP API: ~US$ 1,00 / milhão de requisições
- Lambda: ~US$ 0,20 / milhão de requisições + compute por GB-s
- DynamoDB on-demand: cobrança por requisição além do provisioned free tier

## Cenário esperado (conservador)

Premissas alinhadas aos limites em `internal/limit` (máx. 8 participantes/party, TTL 24h, throttling):

| Métrica/mês | Ordem de grandeza | Comentário |
| --- | --- | --- |
| Parties ativas | dezenas | TTL expira salas |
| Participantes simultâneos | ≤ 8 por party | hard cap no app |
| HTTP (criar/entrar/fila futura) | &lt; 50k | bem abaixo de 1M |
| Lambda invocações | ≈ comandos HTTP + `GET` no fim da faixa | 128–256 MB, &lt;100 ms típico |
| DynamoDB | milhares de leituras/gravações | somente Get/Put/Query (sem Scan crítico) |
| CloudWatch Logs | &lt; 2 GB | logs estruturados com retenção curta |

**Dentro do primeiro ano em conta nova elegível:** tendência a **US$ 0** se o uso ficar nessa faixa e o free tier de API Gateway ainda vigorar.

**Após o free tier de API Gateway ou em conta sem promoção:** o custo segue dominado por volume de **requisições HTTP** e Lambda/DynamoDB, em escala muito baixa para festas pequenas.

## Cenário de pico (stress interno)

O BENE deve recusar operações ao atingir cotas (`limited`) em vez de escalar custo automaticamente.

## Medidas implementadas na fase 1

- Limites em `internal/limit.Default()`
- Rate limit e cota mensal de operações por sessão no store
- TTL de party de 24 h
- Sem `Scan` no caminho crítico (design DynamoDB em `infra/README.md`)
- Alertas de orçamento: configurar manualmente na conta AWS antes do deploy público