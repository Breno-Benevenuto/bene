#!/usr/bin/env bash
# Remove stack BENE na AWS sem terraform.tfstate (nomes do infra/terraform).
# Requer: AWS CLI v2, credenciais com permissão na conta.
set -euo pipefail

REGION="${AWS_REGION:-sa-east-1}"
PROJECT="${BENE_PROJECT_NAME:-bene}"
API_NAME="${PROJECT}-http"
FN_NAME="${PROJECT}-http"
TABLE_NAME="${BENE_TABLE_NAME:-bene}"
ROLE_NAME="${PROJECT}-lambda"
LOG_GROUP="/aws/lambda/${FN_NAME}"

export AWS_DEFAULT_REGION="$REGION"

echo "Account: $(aws sts get-caller-identity --query Account --output text) region=$REGION"

api_id="$(aws apigatewayv2 get-apis --query "Items[?Name=='${API_NAME}'].ApiId | [0]" --output text 2>/dev/null || true)"
if [[ -n "$api_id" && "$api_id" != "None" ]]; then
  echo "Deleting API Gateway HTTP $API_NAME ($api_id)..."
  aws apigatewayv2 delete-api --api-id "$api_id"
else
  echo "API $API_NAME not found (skip)."
fi

if aws lambda get-function --function-name "$FN_NAME" &>/dev/null; then
  echo "Deleting Lambda $FN_NAME..."
  aws lambda delete-function --function-name "$FN_NAME"
else
  echo "Lambda $FN_NAME not found (skip)."
fi

if aws logs describe-log-groups --log-group-name-prefix "$LOG_GROUP" --query 'logGroups[0].logGroupName' --output text 2>/dev/null | grep -q "$LOG_GROUP"; then
  echo "Deleting log group $LOG_GROUP..."
  aws logs delete-log-group --log-group-name "$LOG_GROUP" || true
fi

if aws dynamodb describe-table --table-name "$TABLE_NAME" &>/dev/null; then
  echo "Deleting DynamoDB table $TABLE_NAME..."
  aws dynamodb delete-table --table-name "$TABLE_NAME"
  echo "Waiting for table delete..."
  aws dynamodb wait table-not-exists --table-name "$TABLE_NAME"
else
  echo "Table $TABLE_NAME not found (skip)."
fi

if aws iam get-role --role-name "$ROLE_NAME" &>/dev/null; then
  echo "Cleaning IAM role $ROLE_NAME..."
  for policy_arn in $(aws iam list-attached-role-policies --role-name "$ROLE_NAME" --query 'AttachedPolicies[].PolicyArn' --output text); do
    aws iam detach-role-policy --role-name "$ROLE_NAME" --policy-arn "$policy_arn"
  done
  for inline in $(aws iam list-role-policies --role-name "$ROLE_NAME" --query 'PolicyNames[]' --output text); do
    aws iam delete-role-policy --role-name "$ROLE_NAME" --policy-name "$inline"
  done
  aws iam delete-role --role-name "$ROLE_NAME"
else
  echo "IAM role $ROLE_NAME not found (skip)."
fi

account_id="$(aws sts get-caller-identity --query Account --output text)"
budget_name="${PROJECT}-monthly"
if aws budgets describe-budget --account-id "$account_id" --budget-name "$budget_name" &>/dev/null; then
  echo "Deleting budget $budget_name..."
  aws budgets delete-budget --account-id "$account_id" --budget-name "$budget_name" || true
fi

echo "Done. Verify in AWS Console (sa-east-1)."