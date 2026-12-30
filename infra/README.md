# Infraestrutura

**Hoje (v2 local):** uma VM ou PC do host com `bened` (`BENE_LAN=1` para festa na VPN/LAN). CLI fino nos convidados — ver [docs/desenvolvimento-local.md](../docs/desenvolvimento-local.md).

**Futuro:** Oracle Cloud + Supabase (Postgres), opcional Cloudflare Tunnel — ver [docs/arquitetura.md](../docs/arquitetura.md).

O stack **AWS** (Terraform, Lambda, DynamoDB) foi **removido do repositório** em dez/2025. Se ainda houver recursos na sua conta AWS, apague-os no console ou recupere os scripts de um commit anterior ao merge da PR de limpeza.