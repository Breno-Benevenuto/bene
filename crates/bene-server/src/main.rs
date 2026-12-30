use bene_api::{router, state_from_env};
use bene_core::net;
use bene_core::tools;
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
        tools_dir = %tools::tools_dir_display(),
        "bene.server.stream_only"
    );
    let addr = net::default_listen_addr();
    let state = state_from_env();
    let app = router(state);
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    tracing::info!(%addr, "bened.listening");
    for url in net::join_api_urls(addr.port()) {
        tracing::info!(join_api = %url, "bened.lan.join_hint");
    }
    axum::serve(listener, app).await.expect("serve");
}