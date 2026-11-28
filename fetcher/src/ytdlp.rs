//! Search/fetch backend built on top of the `yt-dlp` command line tool.
//!
//! The original fetcher queries public Invidious instances. Those instances are
//! frequently unreachable. `yt-dlp` is already a required runtime dependency
//! (used by mpv for streaming and by the download feature), and it can talk to
//! YouTube directly, so we use it here to produce search results too.

use crate::{ArtistUnit, ExtendDuration, MusicUnit, PlaylistUnit, ReturnAction};
use serde_json::Value;
use std::process::Stdio;
use std::time::Duration;

fn ytdlp_bin_primary() -> &'static str {
    "yt-dlp"
}

fn ytdlp_bin_fallback() -> &'static str {
    "youtube-dl"
}

/// Minimal application/x-www-form-urlencoded percent-encoding for query strings.
fn urlencode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            b' ' => out.push('+'),
            other => {
                out.push('%');
                out.push_str(&format!("{:02X}", other));
            }
        }
    }
    out
}

async fn run_with_bin(bin: &str, args: &[String]) -> Result<Vec<Value>, ReturnAction> {
    let output = tokio::process::Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .await
        .map_err(|_| ReturnAction::Retry)?;

    // yt-dlp prints one JSON object per line.
    let text = String::from_utf8_lossy(&output.stdout);
    let mut values = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Ok(value) = serde_json::from_str::<Value>(line) {
            values.push(value);
        }
    }

    if values.is_empty() && !output.status.success() {
        return Err(ReturnAction::Failed);
    }

    Ok(values)
}

async fn run_ytdlp(args: &[String]) -> Result<Vec<Value>, ReturnAction> {
    match run_with_bin(ytdlp_bin_primary(), args).await {
        Ok(values) => Ok(values),
        Err(_) => run_with_bin(ytdlp_bin_fallback(), args).await,
    }
}

fn base_args() -> Vec<String> {
    vec![
        "--flat-playlist".to_string(),
        "--dump-json".to_string(),
        "--no-warnings".to_string(),
        "--ignore-errors".to_string(),
        "--no-progress".to_string(),
    ]
}

fn duration_seconds(value: &Value) -> u64 {
    value
        .get("duration")
        .and_then(Value::as_f64)
        .map(|d| if d.is_finite() && d > 0.0 { d as u64 } else { 0 })
        .unwrap_or(0)
}

fn human_duration(seconds: u64) -> String {
    ExtendDuration::to_string(Duration::from_secs(seconds))
}

fn str_field(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn music_from_value(value: &Value) -> Option<MusicUnit> {
    // Only real videos are playable music units.
    match value.get("ie_key").and_then(Value::as_str) {
        Some(key) if key != "Youtube" && key != "YoutubeVideo" => return None,
        _ => {}
    }
    match value.get("_type").and_then(Value::as_str) {
        Some("playlist") | Some("multi_video") | Some("url_transparent") => return None,
        _ => {}
    }

    let id = str_field(value, "id")?;
    let name = str_field(value, "title").unwrap_or_default();
    let artist = str_field(value, "uploader")
        .or_else(|| str_field(value, "channel"))
        .or_else(|| str_field(value, "uploader_id"))
        .unwrap_or_default();

    Some(MusicUnit {
        artist,
        name,
        duration: human_duration(duration_seconds(value)),
        id,
    })
}

fn playlist_from_value(value: &Value) -> Option<PlaylistUnit> {
    let id = str_field(value, "id")?;
    let url = str_field(value, "url").unwrap_or_default();
    // A playlist result points at /playlist?list=...
    let looks_like_playlist = url.contains("list=")
        || value.get("_type").and_then(Value::as_str) == Some("playlist")
        || id.starts_with("PL")
        || id.starts_with("OL")
        || id.starts_with("UU")
        || id.starts_with("RD");
    if !looks_like_playlist {
        return None;
    }
    let name = str_field(value, "title").unwrap_or_default();
    let author = str_field(value, "uploader")
        .or_else(|| str_field(value, "channel"))
        .unwrap_or_default();
    let video_count = value
        .get("playlist_count")
        .and_then(Value::as_u64)
        .map(|n| n.to_string())
        .unwrap_or_else(|| "0".to_string());

    Some(PlaylistUnit {
        name,
        id,
        author,
        video_count,
    })
}

fn artist_from_value(value: &Value) -> Option<ArtistUnit> {
    let id = str_field(value, "id")?;
    let url = str_field(value, "url").unwrap_or_default();
    let looks_like_channel = url.contains("/channel/")
        || url.contains("/@")
        || url.contains("/c/")
        || url.contains("/user/")
        || value.get("ie_key").and_then(Value::as_str) == Some("YoutubeTab");
    if !looks_like_channel {
        return None;
    }
    let name = str_field(value, "title")
        .or_else(|| str_field(value, "channel"))
        .unwrap_or_default();
    let video_count = value
        .get("playlist_count")
        .and_then(Value::as_u64)
        .map(|n| n.to_string())
        .unwrap_or_else(|| "0".to_string());

    Some(ArtistUnit {
        name,
        id,
        video_count,
    })
}

fn slice<T: Clone>(items: &[T], page: usize, per_page: usize) -> Result<Vec<T>, ReturnAction> {
    let lower = page.saturating_mul(per_page);
    if lower >= items.len() {
        return Err(ReturnAction::EOR);
    }
    let upper = std::cmp::min(items.len(), lower + per_page);
    Ok(items[lower..upper].to_vec())
}

/// Search YouTube for music tracks using yt-dlp `ytsearch`.
pub async fn search_music(
    query: &str,
    page: usize,
    item_per_page: usize,
) -> Result<Vec<MusicUnit>, ReturnAction> {
    let want = item_per_page.saturating_mul(page + 1).max(1);
    let count = want + item_per_page; // fetch one extra page for pagination headroom
    let mut args = base_args();
    args.insert(0, format!("ytsearch{}:{}", count, query));
    let values = run_ytdlp(&args).await?;
    let music: Vec<MusicUnit> = values.iter().filter_map(music_from_value).collect();
    slice(&music, page, item_per_page)
}

/// Search YouTube for playlists (YouTube `sp=EgIQAw` filter).
pub async fn search_playlist(
    query: &str,
    page: usize,
    item_per_page: usize,
) -> Result<Vec<PlaylistUnit>, ReturnAction> {
    let count = item_per_page.saturating_mul(page + 2).max(1).to_string();
    let url = format!(
        "https://www.youtube.com/results?search_query={}&sp=EgIQAw%3D%3D",
        urlencode(query)
    );
    let mut args = base_args();
    args.push(url);
    args.push("--playlist-end".to_string());
    args.push(count);
    let values = run_ytdlp(&args).await?;
    let playlists: Vec<PlaylistUnit> = values.iter().filter_map(playlist_from_value).collect();
    slice(&playlists, page, item_per_page)
}

/// Search YouTube for channels/artists (YouTube `sp=EgIQAg` filter).
pub async fn search_artist(
    query: &str,
    page: usize,
    item_per_page: usize,
) -> Result<Vec<ArtistUnit>, ReturnAction> {
    let count = item_per_page.saturating_mul(page + 2).max(1).to_string();
    let url = format!(
        "https://www.youtube.com/results?search_query={}&sp=EgIQAg%3D%3D",
        urlencode(query)
    );
    let mut args = base_args();
    args.push(url);
    args.push("--playlist-end".to_string());
    args.push(count);
    let values = run_ytdlp(&args).await?;
    let artists: Vec<ArtistUnit> = values.iter().filter_map(artist_from_value).collect();
    slice(&artists, page, item_per_page)
}

/// List videos inside a playlist.
pub async fn get_playlist_content(
    playlist_id: &str,
    page: usize,
    item_per_page: usize,
) -> Result<Vec<MusicUnit>, ReturnAction> {
    let url = format!("https://www.youtube.com/playlist?list={}", playlist_id);
    let mut args = base_args();
    args.push(url);
    let values = run_ytdlp(&args).await?;
    let music: Vec<MusicUnit> = values.iter().filter_map(music_from_value).collect();
    slice(&music, page, item_per_page)
}

/// List videos uploaded by a channel.
pub async fn get_videos_of_channel(
    channel_id: &str,
    page: usize,
    item_per_page: usize,
) -> Result<Vec<MusicUnit>, ReturnAction> {
    let url = format!("https://www.youtube.com/channel/{}/videos", channel_id);
    let mut args = base_args();
    args.push(url);
    let values = run_ytdlp(&args).await?;
    let music: Vec<MusicUnit> = values.iter().filter_map(music_from_value).collect();
    slice(&music, page, item_per_page)
}


/// List playlists created by a channel.
pub async fn get_playlist_of_channel(
    channel_id: &str,
    page: usize,
    item_per_page: usize,
) -> Result<Vec<PlaylistUnit>, ReturnAction> {
    let url = format!("https://www.youtube.com/channel/{}/playlists", channel_id);
    let mut args = base_args();
    args.push(url);
    let values = run_ytdlp(&args).await?;
    let playlists: Vec<PlaylistUnit> = values.iter().filter_map(playlist_from_value).collect();
    slice(&playlists, page, item_per_page)
}

/// Best-effort "trending music" list.
///
/// Invidious exposes `/trending?type=Music`, which is tried first by the
/// caller. When Invidious is unreachable we approximate trending with a
/// yt-dlp YouTube search for popular/trending music. Returns up to `count`
/// items (the caller paginates).
pub async fn get_trending_music(
    count: usize,
    region: &str,
) -> Result<Vec<MusicUnit>, ReturnAction> {
    let n = count.max(1);
    let query = if region.trim().is_empty() {
        "trending music".to_string()
    } else {
        format!("trending music {}", region.trim())
    };
    let mut args = base_args();
    args.insert(0, format!("ytsearch{}:{}", n, query));
    let values = run_ytdlp(&args).await?;
    let music: Vec<MusicUnit> = values.iter().filter_map(music_from_value).collect();
    if music.is_empty() {
        Err(ReturnAction::EOR)
    } else {
        Ok(music)
    }
}
