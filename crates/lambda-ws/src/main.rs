use aws_config::BehaviorVersion;
use aws_lambda_events::event::apigw::{ApiGatewayWebsocketProxyRequest, ApiGatewayProxyResponse};
use aws_sdk_apigatewaymanagement::config::Builder as MgmtConfigBuilder;
use aws_sdk_apigatewaymanagement::Client as MgmtClient;
use aws_sdk_dynamodb::Client as DdbClient;
use bene_core::limit::Set;
use bene_party::{PartyError, Service};
use bene_core::session::valid_session;
use bene_store::{DynamoStore, Store};
use lambda_runtime::{service_fn, Error, LambdaEvent};
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .json()
        .init();
    lambda_runtime::run(service_fn(handler)).await
}

async fn handler(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let req = event.payload;
    let route = req.request_context.route_key.as_deref().unwrap_or("");
    let conn_id = req.request_context.connection_id.as_deref().unwrap_or("");
    let table = std::env::var("BENE_TABLE_NAME").map_err(|_| "BENE_TABLE_NAME")?;
    let cfg = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let store = Arc::new(DynamoStore {
        client: DdbClient::new(&cfg),
        table,
    }) as Arc<dyn Store>;
    let parties = Service {
        store: store.clone(),
        limits: Set::default_limits(),
    };

    match route {
        "$connect" => {
            let code = bene_core::code::normalize(
                req.query_string_parameters
                    .first("code")
                    .unwrap_or(""),
            );
            let session = req
                .query_string_parameters
                .first("session")
                .map(str::to_string)
                .or_else(|| {
                    req.headers
                        .get("x-bene-session")
                        .or_else(|| req.headers.get("X-Bene-Session"))
                        .cloned()
                })
                .unwrap_or_default();
            if code.is_empty() || !valid_session(&session) {
                return Ok(ApiGatewayProxyResponse {
                    status_code: 401,
                    ..Default::default()
                });
            }
            let view = match parties.connect(&code, &session, conn_id).await {
                Ok(v) => v,
                Err(e) => return Ok(deny(e)),
            };
            let _ = post_snapshot(&req, conn_id, &view).await;
            Ok(ApiGatewayProxyResponse {
                status_code: 200,
                ..Default::default()
            })
        }
        "$disconnect" => {
            let _ = parties.disconnect(conn_id).await;
            Ok(ApiGatewayProxyResponse {
                status_code: 200,
                ..Default::default()
            })
        }
        _ => Ok(ApiGatewayProxyResponse {
            status_code: 200,
            ..Default::default()
        }),
    }
}

fn deny(err: PartyError) -> ApiGatewayProxyResponse {
    let status = match err {
        PartyError::Forbidden | PartyError::NotFound | PartyError::Invalid => 403,
        PartyError::Limited | PartyError::Full | PartyError::NickTaken => 429,
    };
    ApiGatewayProxyResponse {
        status_code: status,
        ..Default::default()
    }
}

async fn post_snapshot(
    req: &ApiGatewayWebsocketProxyRequest,
    conn_id: &str,
    view: &bene_party::View,
) -> Result<(), Error> {
    let endpoint = std::env::var("BENE_WS_MANAGEMENT_ENDPOINT").unwrap_or_else(|_| {
        format!(
            "https://{}/{}",
            req.request_context.domain_name.as_deref().unwrap_or(""),
            req.request_context.stage.as_deref().unwrap_or("")
        )
    });
    let cfg = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let mgmt_conf = MgmtConfigBuilder::from(&cfg)
        .endpoint_url(endpoint)
        .build();
    let client = MgmtClient::from_conf(mgmt_conf);
    let body = serde_json::json!({
        "type": "party.snapshot",
        "data": view,
    });
    let _ = client
        .post_to_connection()
        .connection_id(conn_id)
        .data(body.to_string().into_bytes().into())
        .send()
        .await;
    Ok(())
}