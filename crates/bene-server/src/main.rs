use bene_api::{router, state_from_env};
use bene_core::tools;
use std::net::SocketAddr;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .json()
        .init();
    if let Err(msg) = tools::require_server_playback_tools() {
        eprintln!("{msg}");
        std::process::exit(1);
    }
    tracing::info!(
        ytdlp = %tools::ytdlp().display(),
        ffplay = %tools::ffplay().display(),
        tools_dir = %tools::tools_dir_display(),
        "bene.tools.ready"
    );
    let addr: SocketAddr = std::env::var("BENE_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8787".into())
        .parse()
        .expect("addr");
    let state = state_from_env();
    let app = router(state);
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    tracing::info!(%addr, "bened.listening");
    axum::serve(listener, app).await.expect("serve");
}