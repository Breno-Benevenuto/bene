use anyhow::{bail, Context, Result};
use bene_core::code;
use bene_core::net;
use bene_core::tools;
use bene_core::id::new_session_id;
use bene_core::playback::{PlaybackState, Track};
use bene_core::session::{valid_nickname, valid_session};
use bene_party::View;
use bene_provider::resolve_query;
use reqwest::StatusCode;
use chrono::Utc;
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

/// Intervalo de poll do `listen-daemon` (GET party); bucket de leitura no servidor.
const PLAYBACK_POLL_SECS: u64 = 3;
use std::time::Duration;

mod listen_daemon;

#[derive(Parser)]
#[command(name = "bene", about = "Parties musicais no terminal")]
struct Cli {
    #[arg(long, global = true)]
    api: Option<String>,
    /// Toca áudio neste PC (yt-dlp + player local).
    #[arg(long, global = true, env = "BENE_LOCAL_PLAYBACK")]
    local_playback: bool,
    /// Só API; não toca áudio neste PC (útil em scripts).
    #[arg(long, global = true, env = "BENE_NO_LISTEN")]
    no_listen: bool,
    /// Bloqueia o terminal no loop de áudio (comportamento antigo; debug).
    #[arg(long, global = true, visible_alias = "wait")]
    foreground: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Config {
        #[command(subcommand)]
        cmd: ConfigCmd,
    },
    Create {
        nickname: Option<String>,
    },
    Join {
        code: String,
        nickname: Option<String>,
    },
    Leave,
    Members,
    Status,
    /// Host: pede música ao servidor. Sem argumentos: mostra faixa atual.
    Play {
        #[arg(trailing_var_arg = true)]
        query: Vec<String>,
    },
    Pause,
    Resume,
    Skip,
    /// Adiciona música à fila (servidor resolve).
    Add {
        query: Vec<String>,
    },
    /// Lista a fila da party.
    Queue,
    Providers,
    Search {
        query: Vec<String>,
    },
    /// Dicas para hospedar na LAN/VPN (servidor em 0.0.0.0).
    Host,
    #[command(hide = true, name = "listen-daemon")]
    ListenDaemon {
        #[arg(long)]
        local_playback: bool,
        #[arg(long)]
        api: Option<String>,
    },
}

#[derive(Subcommand)]
enum ConfigCmd {
    Nickname { name: String },
}

#[derive(Serialize, Deserialize, Default)]
struct FileConfig {
    #[serde(rename = "apiBaseUrl")]
    api_base_url: String,
    #[serde(rename = "sessionId")]
    session_id: String,
    nickname: String,
    #[serde(rename = "partyCode", default, skip_serializing_if = "String::is_empty")]
    party_code: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let no_listen = cli.no_listen;
    let local_playback = cli.local_playback;
    let foreground = cli.foreground;
    let mut cfg = load_config()?;
    if let Some(ref api) = cli.api {
        cfg.api_base_url = api.clone();
    }
    if cfg.session_id.is_empty() {
        cfg.session_id = new_session_id();
        save_config(&cfg)?;
    }
    if cfg.api_base_url.is_empty() {
        cfg.api_base_url = "http://127.0.0.1:8787".into();
    }
    let client = Arc::new(ApiClient {
        base: cfg.api_base_url.trim_end_matches('/').to_string(),
        session: cfg.session_id.clone(),
    });
    match cli.cmd {
        Cmd::ListenDaemon {
            local_playback: daemon_local,
            api,
        } => {
            bene_core::process::free_console();
            if let Some(ref a) = api {
                cfg.api_base_url = a.clone();
            }
            if cfg.api_base_url.is_empty() {
                cfg.api_base_url = "http://127.0.0.1:8787".into();
            }
            let client = Arc::new(ApiClient {
                base: cfg.api_base_url.trim_end_matches('/').to_string(),
                session: cfg.session_id.clone(),
            });
            let code = active_party(&cfg)?;
            listen_daemon::write_listen_pid(std::process::id())?;
            let run = async {
                if daemon_local {
                    run_local_playback_loop(client.clone(), code).await
                } else {
                    run_server_stream_loop(client, &cfg, code).await
                }
            };
            if let Err(e) = run.await {
                eprintln!("listen-daemon encerrou: {e:#}");
            }
            listen_daemon::clear_listen_pid_if_current()?;
            return Ok(());
        }
        Cmd::Config { cmd } => match cmd {
            ConfigCmd::Nickname { name } => {
                if !valid_nickname(&name, 24) {
                    bail!("nickname inválido");
                }
                cfg.nickname = name;
                save_config(&cfg)?;
            }
        },
        Cmd::Create { nickname } => {
            let nick = need_nickname(&cfg, nickname)?;
            let view = client.create(&nick).await?;
            cfg.nickname = nick;
            cfg.party_code = view.code.clone();
            save_config(&cfg)?;
            println!("Party criada: {}", view.code);
            if view.you_are_host {
                println!("Você é o host.");
            }
            print_join_hints(&cfg.api_base_url, &view.code);
            maybe_play_audio(
                client.clone(),
                &cfg,
                &view.code,
                no_listen,
                local_playback,
                foreground,
            )
            .await?;
        }
        Cmd::Join { code, nickname } => {
            let nick = need_nickname(&cfg, nickname)?;
            let view = client.join(&code, &nick).await?;
            cfg.nickname = nick;
            cfg.party_code = view.code.clone();
            save_config(&cfg)?;
            println!("Entrou na party {}", view.code);
            print_members(&view);
            if let Some(t) = view.playback.current.as_ref() {
                print_now_playing(t);
            }
            maybe_play_audio(
                client.clone(),
                &cfg,
                &view.code,
                no_listen,
                local_playback,
                foreground,
            )
            .await?;
        }
        Cmd::Leave => {
            if cfg.party_code.is_empty() {
                bail!("nenhuma party ativa");
            }
            client.leave(&cfg.party_code).await?;
            listen_daemon::stop_listen_daemon()?;
            cfg.party_code.clear();
            save_config(&cfg)?;
            println!("Saiu da party.");
        }
        Cmd::Members => {
            let code = active_party(&cfg)?;
            print_members(&client.get(&code).await?);
        }
        Cmd::Status => {
            println!("API: {}", cfg.api_base_url);
            println!("Nickname: {}", cfg.nickname);
            if cfg.party_code.is_empty() {
                println!("Party: (nenhuma)");
            } else {
                let view = client.get(&cfg.party_code).await?;
                println!("Party: {}", view.code);
                println!("Host: {}", view.you_are_host);
                if let Some(t) = view.playback.current.as_ref() {
                    print_now_playing(t);
                    if view.playback.paused {
                        println!("(pausado)");
                    }
                } else {
                    println!("Nada tocando.");
                }
            }
        }
        Cmd::Play { query } => {
            let code = active_party(&cfg)?;
            let q = query.join(" ").trim().to_string();
            if q.is_empty() {
                let mut view = client.get(&code).await?;
                if view.playback.current.is_none() {
                    if !view.you_are_host {
                        bail!("nada tocando na party — aguarde o host");
                    }
                    if view.playback.queue.is_empty() {
                        bail!("fila vazia — use `bene add <busca>` ou `bene play <busca>`");
                    }
                    view = client.control(&code, "play").await?;
                }
                if let Some(track) = view.playback.current.as_ref() {
                    print_now_playing(track);
                    if view.playback.paused {
                        println!("(pausado)");
                    }
                }
            } else {
                let view = client.get(&code).await?;
                if !view.you_are_host {
                    bail!("só o host pode pedir música");
                }
                let view = if local_playback {
                    println!("Resolvendo localmente «{q}» (yt-dlp)…");
                    let track = resolve_query(&q).map_err(|e| anyhow::anyhow!(e))?;
                    client.play_track(&code, &track).await?
                } else {
                    println!("Pedindo ao servidor: «{q}»…");
                    client.play_query(&code, &q).await?
                };
                if let Some(track) = view.playback.current.as_ref() {
                    print_now_playing(track);
                    if local_playback {
                        println!("Tocando neste PC (--local-playback).");
                    }
                }
            }
            maybe_play_audio(
                client.clone(),
                &cfg,
                &code,
                no_listen,
                local_playback,
                foreground,
            )
            .await?;
        }
        Cmd::Pause => {
            let result = control(&client, &cfg, "pause").await;
            listen_daemon::stop_listen_daemon()?;
            let view = result?;
            if let Some(t) = view.playback.current.as_ref() {
                print_now_playing(t);
            }
            println!("Pausado na party.");
        }
        Cmd::Resume => {
            control_and_sync(
                client.clone(),
                &cfg,
                "resume",
                no_listen,
                local_playback,
                foreground,
            )
            .await?
        }
        Cmd::Skip => {
            control_and_sync(
                client.clone(),
                &cfg,
                "skip",
                no_listen,
                local_playback,
                foreground,
            )
            .await?
        }
        Cmd::Add { query } => {
            let code = active_party(&cfg)?;
            let q = query.join(" ").trim().to_string();
            if q.is_empty() {
                bail!("uso: bene add <texto ou url>");
            }
            println!("Pedindo ao servidor: «{q}»…");
            let view = client.enqueue_query(&code, &q).await?;
            if let Some(t) = view.playback.queue.last() {
                print_now_playing(&t.track);
            }
            let pos = view.playback.queue.len();
            println!("Adicionado à fila (posição {pos}).");
        }
        Cmd::Queue => {
            let code = active_party(&cfg)?;
            print_queue(&client.get(&code).await?);
        }
        Cmd::Providers => {
            for p in client.providers().await? {
                println!("- {}: playback={}", p.name, p.playback_enabled);
                println!("  {}", p.limitation);
            }
        }
        Cmd::Search { query } => {
            let q = query.join(" ").trim().to_string();
            if q.is_empty() {
                bail!("uso: bene search <texto ou url>");
            }
            println!("Buscando no servidor: «{q}»…");
            let track = client.resolve(&q).await?;
            print_now_playing(&track);
            if !track.webpage_url.is_empty() {
                println!("  {}", track.webpage_url);
            }
        }
        Cmd::Host => {
            print_host_guide(&cfg.api_base_url);
        }
    }
    Ok(())
}

async fn control_and_sync(
    client: Arc<ApiClient>,
    cfg: &FileConfig,
    action: &str,
    no_listen: bool,
    local_playback: bool,
    foreground: bool,
) -> Result<()> {
    let view = control(&client, cfg, action).await?;
    if let Some(track) = view.playback.current.as_ref() {
        print_now_playing(track);
    }
    if view.playback.current.is_some() && !view.playback.paused {
        let code = active_party(cfg)?;
        maybe_play_audio(
            client,
            cfg,
            &code,
            no_listen,
            local_playback,
            foreground,
        )
        .await?;
    } else {
        listen_daemon::stop_listen_daemon()?;
        println!("Fila vazia / parado.");
    }
    Ok(())
}

/// Padrão: escuta o stream do servidor neste PC (Oracle + CLI remoto).
async fn maybe_play_audio(
    client: Arc<ApiClient>,
    cfg: &FileConfig,
    code: &str,
    no_listen: bool,
    local_playback: bool,
    foreground: bool,
) -> Result<()> {
    if no_listen {
        listen_daemon::stop_listen_daemon()?;
        println!("(sem áudio local; omita --no-listen para ouvir)");
        return Ok(());
    }
    if !local_playback {
        if let Err(msg) = tools::require_client_player() {
            bail!("{msg}");
        }
    }
    if foreground {
        if local_playback {
            run_playback_loop(client, cfg, code.to_string(), true).await?;
        } else {
            println!("Conectando ao stream do servidor…");
            run_playback_loop(client, cfg, code.to_string(), false).await?;
        }
        return Ok(());
    }
    let pid =
        listen_daemon::ensure_listen_daemon(local_playback, Some(&cfg.api_base_url))?;
    if local_playback {
        println!("Tocando em segundo plano neste PC (daemon PID {pid}).");
    } else {
        println!("Stream em segundo plano (daemon PID {pid}); use pause / resume / skip no mesmo terminal.");
    }
    Ok(())
}

fn print_join_hints(api_base: &str, party_code: &str) {
    let port = net::port_from_api_base(api_base);
    let urls = net::join_api_urls(port);
    if urls.is_empty() {
        return;
    }
    println!();
    println!("Amigos na mesma VPN/LAN (sem abrir porta na internet):");
    for url in &urls {
        let norm = code::normalize(party_code);
        println!("  bene join {norm} --api {url}");
    }
    println!(
        "(Servidor: BENE_LAN=1 ou BENE_ADDR=0.0.0.0:{port}; áudio protegido por código da party + sessionId.)"
    );
}

fn print_host_guide(api_base: &str) {
    let port = net::port_from_api_base(api_base);
    println!("Hospedar festa na LAN/VPN (sem cloud):");
    println!();
    println!("1) No PC que toca o áudio, suba o servidor em todas as interfaces:");
    println!("     BENE_LAN=1 cargo run -p bene-server");
    println!("   ou: BENE_ADDR=0.0.0.0:{port} cargo run -p bene-server");
    println!();
    println!("2) Neste PC, crie a party:");
    println!("     bene create");
    println!("   API atual: {api_base}");
    println!();
    println!("3) Amigos (exemplo após create):");
    print_join_hints(api_base, "CODIGO");
    println!();
    println!(
        "Segurança: use VPN (ex.: Tailscale 100.x) ou Wi‑Fi doméstico; evite port-forward. \
         O stream exige membro da party (`GET …/stream?session=`)."
    );
}

fn party_http_err(e: reqwest::Error, code: &str) -> anyhow::Error {
    if e.status() == Some(StatusCode::NOT_FOUND) {
        return anyhow::anyhow!(
            "party {code} não existe no servidor.\n\
             O bene-server guarda parties só em memória: se você reiniciou o servidor, a party sumiu.\n\
             Com o servidor ligado, rode de novo: `bene create` (ou `bene join <código>`).\n\
             API: {e}"
        );
    }
    if e.status() == Some(StatusCode::FORBIDDEN) {
        return anyhow::anyhow!(
            "sem acesso à party {code} (sessão não é membro). Use `bene join` ou `bene create`.\n\
             API: {e}"
        );
    }
    e.into()
}

async fn run_playback_loop(
    client: Arc<ApiClient>,
    cfg: &FileConfig,
    code: String,
    local_playback: bool,
) -> Result<()> {
    if local_playback {
        run_local_playback_loop(client, code).await
    } else {
        run_server_stream_loop(client, cfg, code).await
    }
}

/// Escuta o stream HTTP do `bene-server` (v2 local); reage a pause/skip pelo GET.
async fn run_server_stream_loop(
    client: Arc<ApiClient>,
    cfg: &FileConfig,
    code: String,
) -> Result<()> {
    let _ = cfg;
    loop {
        let view = match client.get(&code).await {
            Ok(v) => v,
            Err(_) => break,
        };
        let Some(track) = view.playback.current.clone() else {
            tokio::time::sleep(Duration::from_secs(2)).await;
            continue;
        };
        if view.playback.paused {
            println!("Pausado — aguardando resume do host…");
            loop {
                tokio::time::sleep(Duration::from_secs(PLAYBACK_POLL_SECS)).await;
                let v = client.get(&code).await?;
                if !v.playback.paused {
                    break;
                }
                if v.playback.current.is_none() {
                    return Ok(());
                }
            }
            continue;
        }
        let offset = playback_offset_secs(&view.playback);
        if offset > 0 {
            println!("Stream do servidor (a partir de {offset}s)…");
        } else {
            println!("Stream do servidor…");
        }
        print_now_playing(&track);
        let url = client.stream_url(&code);
        let vid = track.video_id.clone();
        let is_host = view.you_are_host;
        let mut play = tokio::task::spawn_blocking({
            let url = url.clone();
            move || play_stream_url(&url)
        });
        let client_poll = client.clone();
        let code_poll = code.clone();
        let mut stream_ended = false;
        loop {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(PLAYBACK_POLL_SECS)) => {
                    let Ok(v) = client_poll.get(&code_poll).await else {
                        break;
                    };
                    if v.playback.paused {
                        break;
                    }
                    let cur_id = v.playback.current.as_ref().map(|t| t.video_id.as_str());
                    if cur_id != Some(vid.as_str()) {
                        break;
                    }
                }
                res = &mut play => {
                    let _ = res;
                    stream_ended = true;
                    break;
                }
            }
        }
        if !stream_ended {
            play.abort();
        }
        let view = match client.get(&code).await {
            Ok(v) => v,
            Err(_) => break,
        };
        let Some(cur) = view.playback.current.as_ref() else {
            tokio::time::sleep(Duration::from_secs(2)).await;
            continue;
        };
        if cur.video_id != vid {
            continue;
        }
        if is_host && !view.playback.paused {
            let view = client.control(&code, "skip").await?;
            if view.playback.current.is_some() && !view.playback.paused {
                continue;
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    Ok(())
}

fn play_stream_url(url: &str) -> Result<()> {
    use bene_core::process;
    use std::process::Command;
    let mut cmd = Command::new(tools::ffplay());
    process::hide_console(&mut cmd);
    let status = cmd
        .args(["-nodisp", "-autoexit", "-loglevel", "quiet", url])
        .status()
        .context("ffplay (instale ffmpeg)")?;
    if !status.success() {
        bail!("ffplay saiu com código {:?}", status.code());
    }
    Ok(())
}

/// Toca localmente enquanto houver faixa atual na party; no fim da duração faz GET (sem polling).
/// O host avança a fila via API (`skip`); convidados só atualizam estado e seguem a faixa nova.
async fn run_local_playback_loop(client: Arc<ApiClient>, code: String) -> Result<()> {
    loop {
        let view = match client.get(&code).await {
            Ok(v) => v,
            Err(_) => break,
        };
        let Some(track) = view.playback.current.clone() else {
            tokio::time::sleep(Duration::from_secs(2)).await;
            continue;
        };
        if view.playback.paused {
            println!("Pausado — aguardando resume do host…");
            loop {
                tokio::time::sleep(Duration::from_secs(PLAYBACK_POLL_SECS)).await;
                let v = client.get(&code).await?;
                if !v.playback.paused {
                    break;
                }
                if v.playback.current.is_none() {
                    return Ok(());
                }
            }
            continue;
        }
        let offset = playback_offset_secs(&view.playback);
        let is_host = view.you_are_host;
        play_with_end_timer(client.clone(), code.clone(), track.clone(), offset, is_host).await?;

        let view = match client.get(&code).await {
            Ok(v) => v,
            Err(_) => break,
        };
        let Some(cur) = view.playback.current.as_ref() else {
            tokio::time::sleep(Duration::from_secs(2)).await;
            continue;
        };
        if cur.video_id != track.video_id {
            continue;
        }
        if view.you_are_host && !view.playback.paused {
            let view = client.control(&code, "skip").await?;
            if view.playback.current.is_some() && !view.playback.paused {
                continue;
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    Ok(())
}

async fn play_with_end_timer(
    client: Arc<ApiClient>,
    code: String,
    track: Track,
    offset_secs: u64,
    is_host: bool,
) -> Result<()> {
    let duration = track.duration_secs.max(1) as u64;
    let wait_after_start = duration.saturating_sub(offset_secs);

    let track_play = track.clone();
    let play_handle =
        tokio::task::spawn_blocking(move || bene_playback::play_track(&track_play, offset_secs));

    let client_poll = client.clone();
    let vid = track.video_id.clone();
    let poll = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(wait_after_start)).await;
        let Ok(view) = client_poll.get(&code).await else {
            return;
        };
        let Some(cur) = view.playback.current.as_ref() else {
            return;
        };
        if cur.video_id != vid || view.playback.paused {
            return;
        }
        if is_host {
            match client_poll.control(&code, "skip").await {
                Ok(view2) => {
                    if let Some(next) = view2.playback.current.as_ref() {
                        println!("— avanço automático na fila.");
                        print_now_playing(next);
                    } else {
                        println!("— fila terminou.");
                    }
                }
                Err(e) => eprintln!("auto-advance falhou: {e:#}"),
            }
        } else {
            println!("— faixa terminou; use `bene play` para sincronizar com o host.");
        }
    });

    let _ = play_handle.await??;
    poll.abort();
    Ok(())
}

fn playback_offset_secs(pb: &PlaybackState) -> u64 {
    pb.elapsed_secs(Utc::now()) as u64
}

fn print_now_playing(t: &Track) {
    if t.artist.is_empty() {
        println!("▶ {}", t.title);
    } else {
        println!("▶ {} — {}", t.title, t.artist);
    }
    if t.duration_secs > 0 {
        println!("  duração: {}s", t.duration_secs);
    }
}

struct ApiClient {
    base: String,
    session: String,
}

#[derive(Deserialize)]
struct ProviderStatus {
    name: String,
    #[serde(rename = "playbackEnabled")]
    playback_enabled: bool,
    limitation: String,
}

#[derive(Deserialize)]
struct ProviderResp {
    providers: Vec<ProviderStatus>,
}

impl ApiClient {
    fn stream_url(&self, code: &str) -> String {
        let code = code::normalize(code);
        format!(
            "{}/v1/parties/{}/stream?session={}",
            self.base,
            code,
            urlencoding::encode(&self.session)
        )
    }

    async fn create(&self, nickname: &str) -> Result<View> {
        self.post_json("/v1/parties", serde_json::json!({ "nickname": nickname }))
            .await
    }
    async fn join(&self, code: &str, nickname: &str) -> Result<View> {
        let code = code::normalize(code);
        self.post_json(
            &format!("/v1/parties/{code}/join"),
            serde_json::json!({ "nickname": nickname }),
        )
        .await
    }
    async fn leave(&self, code: &str) -> Result<()> {
        let code = code::normalize(code);
        let _: serde_json::Value = self
            .post_json(&format!("/v1/parties/{code}/leave"), serde_json::json!({}))
            .await?;
        Ok(())
    }
    async fn get(&self, code: &str) -> Result<View> {
        let code = code::normalize(code);
        let url = format!("{}/v1/parties/{code}", self.base);
        let resp = self
            .http_long()?
            .get(url)
            .header("X-Bene-Session", &self.session)
            .send()
            .await?;
        let resp = resp
            .error_for_status()
            .map_err(|e| party_http_err(e, &code))?;
        Ok(resp.json().await?)
    }
    async fn play_track(&self, code: &str, track: &Track) -> Result<View> {
        let code = code::normalize(code);
        self.post_json_long(
            &format!("/v1/parties/{code}/play"),
            serde_json::json!({ "track": track }),
        )
        .await
    }
    async fn play_query(&self, code: &str, query: &str) -> Result<View> {
        let code = code::normalize(code);
        self.post_json_long(
            &format!("/v1/parties/{code}/play"),
            serde_json::json!({ "query": query }),
        )
        .await
    }
    async fn enqueue_query(&self, code: &str, query: &str) -> Result<View> {
        let code = code::normalize(code);
        self.post_json_long(
            &format!("/v1/parties/{code}/queue"),
            serde_json::json!({ "query": query }),
        )
        .await
    }
    async fn resolve(&self, query: &str) -> Result<Track> {
        self.post_json_long("/v1/resolve", serde_json::json!({ "query": query }))
            .await
    }
    async fn control(&self, code: &str, action: &str) -> Result<View> {
        let code = code::normalize(code);
        let url = format!("{}/v1/parties/{code}/control/{action}", self.base);
        let resp = self
            .http()?
            .post(url)
            .header("X-Bene-Session", &self.session)
            .json(&serde_json::json!({}))
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }
    async fn providers(&self) -> Result<Vec<ProviderStatus>> {
        let url = format!("{}/v1/providers", self.base);
        let resp = self
            .http()?
            .get(url)
            .header("X-Bene-Session", &self.session)
            .send()
            .await?
            .error_for_status()?;
        let body: ProviderResp = resp.json().await?;
        Ok(body.providers)
    }
    async fn post_json<T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<T> {
        self.post_json_inner(path, body, false).await
    }
    async fn post_json_long<T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<T> {
        self.post_json_inner(path, body, true).await
    }
    async fn post_json_inner<T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        body: serde_json::Value,
        long: bool,
    ) -> Result<T> {
        let url = format!("{}{path}", self.base);
        let client = if long { self.http_long()? } else { self.http()? };
        let resp = client
            .post(url)
            .header("X-Bene-Session", &self.session)
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }
    fn http(&self) -> Result<reqwest::Client> {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .context("http client")
    }
    fn http_long(&self) -> Result<reqwest::Client> {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .context("http client")
    }
}

impl Clone for ApiClient {
    fn clone(&self) -> Self {
        Self {
            base: self.base.clone(),
            session: self.session.clone(),
        }
    }
}

async fn control(client: &ApiClient, cfg: &FileConfig, action: &str) -> Result<View> {
    let code = active_party(cfg)?;
    client.control(&code, action).await
}

fn need_nickname(cfg: &FileConfig, arg: Option<String>) -> Result<String> {
    if let Some(n) = arg.filter(|s| !s.trim().is_empty()) {
        return Ok(n.trim().to_string());
    }
    if !cfg.nickname.trim().is_empty() {
        return Ok(cfg.nickname.trim().to_string());
    }
    bail!("defina um nickname: bene config nickname <nome>")
}

fn active_party(cfg: &FileConfig) -> Result<String> {
    if cfg.party_code.is_empty() {
        bail!("entre em uma party primeiro");
    }
    Ok(cfg.party_code.clone())
}

fn config_path() -> Result<PathBuf> {
    let base = dirs::config_dir().context("config dir")?;
    Ok(base.join("bene").join("config.json"))
}

fn load_config() -> Result<FileConfig> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(FileConfig::default());
    }
    let data = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&data)?)
}

fn save_config(cfg: &FileConfig) -> Result<()> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if !cfg.session_id.is_empty() && !valid_session(&cfg.session_id) {
        bail!("session id inválido no config");
    }
    std::fs::write(path, serde_json::to_string_pretty(cfg)?)?;
    Ok(())
}

fn print_members(view: &View) {
    for m in &view.members {
        let tag = if m.self_member == Some(true) {
            " (você)"
        } else {
            ""
        };
        println!("- {} [{}]{}", m.nickname, m.role, tag);
    }
}

fn print_queue(view: &View) {
    if let Some(t) = view.playback.current.as_ref() {
        print!("▶ agora: ");
        if t.artist.is_empty() {
            println!("{}", t.title);
        } else {
            println!("{} — {}", t.title, t.artist);
        }
    } else {
        println!("(nada tocando)");
    }
    if view.playback.queue.is_empty() {
        println!("Fila: (vazia)");
        return;
    }
    println!("Fila:");
    for (i, item) in view.playback.queue.iter().enumerate() {
        let t = &item.track;
        let who = &item.added_by;
        if t.artist.is_empty() {
            println!("  {}. {} [{}]", i + 1, t.title, who);
        } else {
            println!("  {}. {} — {} [{}]", i + 1, t.title, t.artist, who);
        }
    }
}
