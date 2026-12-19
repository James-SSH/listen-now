#![feature(share_trait)]
use crate::server_fn::{get_player_state, ws_compat};
use axum::Router;
use axum::http::HeaderValue;
use axum::routing::{get, post};
use std::clone::Share;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::cors::CorsLayer;
use tracing::log::Level;
use tracing_subscriber::util::SubscriberInitExt;

mod middle;
mod server_fn;
mod ws_compat;

const LOCAL_HOST: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, PORT));
const PORT: u16 = 3001;

#[derive(Debug, Default)]
pub struct PlayerState {
    source: String,
    title: String,
    artist: String,
    album: String,
    album_art: String,
    timecode_total_duration: u16,
    timecode_now: u16,
    playing: bool,
    dirty: bool,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt().init();

    let new_player_state: Arc<Mutex<PlayerState>> = Arc::default();

    let ws_compat = Router::new()
        .route("/player", post(ws_compat))
        .with_state(new_player_state.share());

    let server_discord = Router::new()
        .route("/player", get(get_player_state))
        .layer(axum::middleware::from_fn_with_state(
            new_player_state.share(),
            middle::player_playing,
        ))
        .layer(
            CorsLayer::new().allow_origin(
                [
                    "https://discord.com",
                    "https://ptb.discord.com",
                    "https://canary.discord.com",
                ]
                .map(|v| v.parse::<HeaderValue>().unwrap()),
            ),
        )
        .with_state(new_player_state);

    let server = Router::new()
        .nest("/browser", ws_compat)
        .nest("/discord", server_discord)
        .layer(tower_http::trace::TraceLayer::new_for_http());

    let tcp_listener = tokio::net::TcpListener::bind(LOCAL_HOST).await?;

    axum::serve(tcp_listener, server).await?;

    Ok(())
}
