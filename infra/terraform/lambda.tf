locals {
  http_zip = abspath("${path.module}/${var.http_zip_path}")
}

resource "aws_cloudwatch_log_group" "http" {
  name              = "/aws/lambda/${var.project_name}-http"
  retention_in_days = var.log_retention_days
}

resource "aws_lambda_function" "http" {
  function_name = "${var.project_name}-http"
  role          = aws_iam_role.lambda.arn
  handler       = "bootstrap"
  runtime       = "provided.al2023"
  architectures = ["x86_64"]

  filename         = local.http_zip
  source_code_hash = filebase64sha256(local.http_zip)

  memory_size = var.http_lambda_memory
  timeout     = var.lambda_timeout

  environment {
    variables = {
      BENE_TABLE_NAME = aws_dynamodb_table.bene.name
      RUST_LOG        = "info"
    }
  }

  depends_on = [
    aws_cloudwatch_log_group.http,
    aws_iam_role_policy_attachment.lambda_basic,
    aws_iam_role_policy.lambda_app,
  ]
}