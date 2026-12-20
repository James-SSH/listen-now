use crate::ws_compat::Event;
use crate::{PlayerState, ws_compat as ws};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use std::sync::Arc;
use tokio::sync::Mutex;

pub type PlayerStateVariable = State<Arc<Mutex<PlayerState>>>;

// Browser --> Server Communication
pub async fn ws_compat(
    State(p_state): State<Arc<Mutex<PlayerState>>>,
    Json(ws_response): Json<ws::WsCompat>,
) -> StatusCode {
    let mut rw_lock = p_state.lock().await;

    match ws_response.event_name {
        Event::NowPlaying => {
            tracing::info!("Now Playing");
            let player_state: PlayerState = ws_response.into();
            *rw_lock = player_state;
            rw_lock.dirty = true;
        }
        Event::Paused => {
            tracing::info!("Paused");
            rw_lock.playing = false
        }
        Event::ResumedPlaying => {
            tracing::info!("Resumed");
            rw_lock.playing = true;
            rw_lock.dirty = true;
            rw_lock.timecode_now = ws_response.get_current_time()
        }
        Event::Scrobble => {
            tracing::info!("Scrobbling");
            let player_state: PlayerState = ws_response.into();
            *rw_lock = player_state;
            rw_lock.playing = true;
            rw_lock.dirty = true;
        }
        Event::Loved => {
            tracing::info!("User liked track <3")
        }
    }

    StatusCode::OK
}

// Server -> Discord
#[derive(serde_derive::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerGet {
    // TODO: Determine how to reduce unnecessary allocations
    source: String,
    artist: String,
    title: String,
    album: String,
    song_url: String,
    album_art: String,
    total_duration: u16,
    is_playing: bool,
    current_timecode: Option<u16>,
}

pub async fn get_player_state(
    State(p_state): PlayerStateVariable,
) -> Result<Json<PlayerGet>, StatusCode> {
    let mut rw_lock = p_state.lock().await;

    let player_info = PlayerGet {
        source: rw_lock.source.clone(),
        artist: rw_lock.artist.clone(),
        title: rw_lock.title.clone(),
        song_url: rw_lock.song_location.clone(),
        album: rw_lock.album.clone(),
        album_art: rw_lock.album_art.clone(),
        total_duration: rw_lock.timecode_total_duration,
        is_playing: rw_lock.playing,
        current_timecode: if rw_lock.dirty {
            Some(rw_lock.timecode_now)
        } else {
            None
        },
    };

    rw_lock.dirty = false;

    Ok(Json(player_info))
}

// Server Internal
