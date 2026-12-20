use crate::PlayerState;
use serde_derive::{Deserialize, Serialize};

// https://github.com/web-scrobbler/web-scrobbler
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WsCompat {
    pub event_name: Event,
    data: Data,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Event {
    NowPlaying,
    Paused,
    ResumedPlaying,
    Scrobble,
    Loved,
}

impl WsCompat {
    pub fn get_current_time(&self) -> u16 {
        self.data.song.parsed.current_time.unwrap_or_default()
    }
}

impl Into<PlayerState> for WsCompat {
    fn into(self) -> PlayerState {
        PlayerState {
            source: self.data.song.metadata.label,
            title: self.data.song.parsed.track,
            artist: self.data.song.parsed.artist,
            song_location: self.data.song.parsed.origin_url,
            album: self.data.song.processed.album.unwrap_or_default(),
            album_art: self.data.song.metadata.track_art_url.unwrap_or_else(|| self.data.song.parsed.track_art.unwrap_or_default()),
            timecode_total_duration: self.data.song.parsed.duration,
            timecode_now: self.data.song.parsed.current_time.unwrap_or_default(),
            playing: self.data.song.parsed.is_playing,
            dirty: true,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Data {
    song: Song,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    metadata: Meta,
    parsed: TrackInfo,
    processed: AlbumInfo,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    label: String,
    track_art_url: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackInfo {
    artist: String,
    current_time: Option<u16>,
    duration: u16,
    is_playing: bool,
    track: String,
    track_art: Option<String>,
    origin_url: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumInfo {
    album: Option<String>,
}
