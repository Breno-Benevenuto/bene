output "http_invoke_url" {
  description = "URL base para o CLI (--api)."
  value       = aws_apigatewayv2_stage.http.invoke_url
}

output "dynamodb_table_name" {
  value = aws_dynamodb_table.bene.name
}

output "free_tier_note" {
  value = "Stack HTTP-only (sem WebSocket). Meta de custo zero depende da elegibilidade da conta e do volume. Veja docs/custos.md."
}