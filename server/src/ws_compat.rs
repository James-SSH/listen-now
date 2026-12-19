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

impl Into<PlayerState> for WsCompat {
    fn into(self) -> PlayerState {
        PlayerState {
            source: self.data.song.metadata.label,
            title: self.data.song.parsed.track,
            artist: self.data.song.parsed.artist,
            album: self.data.song.processed.album,
            album_art: self.data.song.metadata.track_art_url,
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
    track_art_url: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackInfo {
    artist: String,
    current_time: Option<u16>,
    duration: u16,
    is_playing: bool,
    track: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumInfo {
    album: String,
}
