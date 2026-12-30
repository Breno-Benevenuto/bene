# Custos de infraestrutura

## Hoje: festa local / LAN / VPN

| Custo | Observação |
| --- | --- |
| **US$ 0 de cloud** no caminho quente | Host roda `bened` no próprio PC ou na LAN; sem AWS/Lambda no runtime |
| Banda | Wi‑Fi/VPN entre amigos; Tailscale etc. |
| Ferramentas | yt-dlp/ffmpeg via `setup-tools` ou instalador Windows |

Limitação principal: egress e CPU no **PC do host**, não fatura de API.

## Alvo futuro (Oracle + Supabase)

| Serviço | Plano típico | Observação |
| --- | --- | --- |
| Oracle Cloud VM (ARM Always Free) | US$ 0 | Compute + egress com cota; **stream de áudio** consome banda |
| Supabase | Free → Pro | Postgres + Realtime; festas pequenas costumam caber no free |
| Cloudflare Tunnel | Free (opcional) | HTTPS sem domínio próprio |

**Não é garantia de R$ 0** com muitos ouvintes simultâneos ou VM ligada 24/7 fora do Always Free. Monitorar billing na Oracle e limites do Supabase.

## AWS (histórico)

O repositório **não** inclui mais Terraform/Lambda. Estimativas AWS antigas foram removidas; se você ainda tem recursos na conta, encerre-os pelo console AWS.