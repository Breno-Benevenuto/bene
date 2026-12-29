variable "aws_region" {
  description = "Região AWS (use uma só para todos os recursos)."
  type        = string
  default     = "sa-east-1"
}

variable "project_name" {
  type    = string
  default = "bene"
}

variable "table_name" {
  type    = string
  default = "bene"
}

variable "http_lambda_memory" {
  description = "Memória baixa para custo mínimo."
  type        = number
  default     = 128
}

variable "lambda_timeout" {
  type    = number
  default = 10
}

variable "log_retention_days" {
  description = "Reduz custo de CloudWatch Logs."
  type        = number
  default     = 7
}

variable "monthly_budget_limit_usd" {
  description = "Alerta de orçamento (não bloqueia uso)."
  type        = string
  default     = "5"
}

variable "budget_email" {
  description = "E-mail para alertas AWS Budgets (opcional)."
  type        = string
  default     = ""
}

variable "http_zip_path" {
  description = "Zip da Lambda HTTP (bootstrap)."
  type        = string
  default     = "../../dist/bene-http.zip"
}
