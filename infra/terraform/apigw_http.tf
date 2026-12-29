resource "aws_apigatewayv2_api" "http" {
  name          = "${var.project_name}-http"
  protocol_type = "HTTP"

  cors_configuration {
    allow_headers = ["content-type", "x-bene-session", "x-request-id"]
    allow_methods = ["GET", "POST", "OPTIONS"]
    allow_origins = ["*"]
    max_age       = 300
  }
}

resource "aws_apigatewayv2_integration" "http" {
  api_id                 = aws_apigatewayv2_api.http.id
  integration_type       = "AWS_PROXY"
  integration_uri        = aws_lambda_function.http.invoke_arn
  integration_method     = "POST"
  payload_format_version = "2.0"
}

resource "aws_apigatewayv2_route" "health" {
  api_id    = aws_apigatewayv2_api.http.id
  route_key = "GET /health"
  target    = "integrations/${aws_apigatewayv2_integration.http.id}"
}

resource "aws_apigatewayv2_route" "providers" {
  api_id    = aws_apigatewayv2_api.http.id
  route_key = "GET /v1/providers"
  target    = "integrations/${aws_apigatewayv2_integration.http.id}"
}

resource "aws_apigatewayv2_route" "parties_create" {
  api_id    = aws_apigatewayv2_api.http.id
  route_key = "POST /v1/parties"
  target    = "integrations/${aws_apigatewayv2_integration.http.id}"
}

resource "aws_apigatewayv2_route" "parties_join" {
  api_id    = aws_apigatewayv2_api.http.id
  route_key = "POST /v1/parties/{code}/join"
  target    = "integrations/${aws_apigatewayv2_integration.http.id}"
}

resource "aws_apigatewayv2_route" "parties_leave" {
  api_id    = aws_apigatewayv2_api.http.id
  route_key = "POST /v1/parties/{code}/leave"
  target    = "integrations/${aws_apigatewayv2_integration.http.id}"
}

resource "aws_apigatewayv2_route" "parties_get" {
  api_id    = aws_apigatewayv2_api.http.id
  route_key = "GET /v1/parties/{code}"
  target    = "integrations/${aws_apigatewayv2_integration.http.id}"
}

resource "aws_apigatewayv2_route" "parties_play" {
  api_id    = aws_apigatewayv2_api.http.id
  route_key = "POST /v1/parties/{code}/play"
  target    = "integrations/${aws_apigatewayv2_integration.http.id}"
}

resource "aws_apigatewayv2_route" "parties_queue" {
  api_id    = aws_apigatewayv2_api.http.id
  route_key = "POST /v1/parties/{code}/queue"
  target    = "integrations/${aws_apigatewayv2_integration.http.id}"
}

resource "aws_apigatewayv2_route" "parties_control" {
  api_id    = aws_apigatewayv2_api.http.id
  route_key = "POST /v1/parties/{code}/control/{action}"
  target    = "integrations/${aws_apigatewayv2_integration.http.id}"
}

resource "aws_apigatewayv2_stage" "http" {
  api_id      = aws_apigatewayv2_api.http.id
  name        = "prod"
  auto_deploy = true
}

resource "aws_lambda_permission" "http_apigw" {
  statement_id  = "AllowAPIGatewayInvoke"
  action        = "lambda:InvokeFunction"
  function_name = aws_lambda_function.http.function_name
  principal     = "apigateway.amazonaws.com"
  source_arn    = "${aws_apigatewayv2_api.http.execution_arn}/*/*"
}