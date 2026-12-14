// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2025 Fezzik the Giant

use anyhow::{Result, bail};
use serde_json::json;
use std::path::Path;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio::time::{Duration, interval};

const SOCKET_PATH: &str = "/tmp/riptide-mpv.sock";

#[derive(Debug)]
pub enum PlayerCmd {
    Play(String),
    /// Queue this URL behind the current track, replacing whatever was queued.
    SetNext(String),
    /// Drop whatever is queued behind the current track.
    ClearNext,
    TogglePause,
    /// Absolute pause state; idempotent, unlike `TogglePause`.
    SetPaused(bool),
    Stop,
    SetMediaTitle(String),
    ChangeVolume(i8),
    /// Absolute level, used to restore the saved volume at startup.
    SetVolume(u8),
    /// Absolute position in seconds within the current track.
    SeekAbsolute(f64),
}

#[derive(Debug, Clone)]
pub enum PlayerEvent {
    TrackStarted,
    TrackEnded,
    Position(f64),
    Duration(f64),
    Paused(bool),
    SampleRate(u32),
    Codec(String),
    Error(String),
    CurrVolume(u8),
    /// A media key or macOS Now Playing control that mpv received.
    MediaKey(MediaKey),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKey {
    Next,
    Previous,
    PlayPause,
    Play,
    Pause,
}

/// mpv handles media keys itself by default, so NEXT would advance its own
/// prefetched playlist without the app noticing. Rebind them to messages the
/// app turns into its own queue commands. macOS Control Center sends its Play
/// and Pause buttons as PLAYONLY and PAUSEONLY, not PLAYPAUSE, so those need
/// binding too or Play on a finished queue would unpause an idle mpv.
const MEDIA_KEY_BINDINGS: [(&str, &str, MediaKey); 7] = [
    ("NEXT", "riptide-next", MediaKey::Next),
    ("PREV", "riptide-prev", MediaKey::Previous),
    ("PLAYPAUSE", "riptide-playpause", MediaKey::PlayPause),
    ("PLAY", "riptide-play", MediaKey::Play),
    ("PLAYONLY", "riptide-play", MediaKey::Play),
    ("PAUSE", "riptide-pause", MediaKey::Pause),
    ("PAUSEONLY", "riptide-pause", MediaKey::Pause),
];

fn media_key_for_message(message: &str) -> Option<MediaKey> {
    MEDIA_KEY_BINDINGS
        .iter()
        .find(|(_, m, _)| *m == message)
        .map(|(_, _, key)| *key)
}

pub struct PlayerWorker {
    cmd_rx: mpsc::UnboundedReceiver<PlayerCmd>,
    event_tx: mpsc::UnboundedSender<PlayerEvent>,
}

impl PlayerWorker {
    pub fn new(
        cmd_rx: mpsc::UnboundedReceiver<PlayerCmd>,
        event_tx: mpsc::UnboundedSender<PlayerEvent>,
    ) -> Self {
        Self { cmd_rx, event_tx }
    }

    pub async fn run(mut self) {
        // Start mpv and keep the child handle so we can kill it on exit.
        let mut child = match self.start_mpv().await {
            Ok(c) => c,
            Err(e) => {
                let _ = self.event_tx.send(PlayerEvent::Error(e.to_string()));
                return;
            }
        };

        let stream = match self.connect_socket().await {
            Ok(s) => s,
            Err(e) => {
                let _ = self.event_tx.send(PlayerEvent::Error(e.to_string()));
                return;
            }
        };

        let (read_half, write_half) = stream.into_split();

        // Channel for IPC write commands
        let (ipc_tx, ipc_rx) = mpsc::unbounded_channel::<IpcRequest>();

        // Spawn write task
        let _write_task = tokio::spawn(write_loop(write_half, ipc_rx));

        // Spawn read task
        let event_tx_clone = self.event_tx.clone();
        let _read_task = tokio::spawn(read_loop(read_half, event_tx_clone));

        for (key, message, _) in MEDIA_KEY_BINDINGS {
            let _ = ipc_tx.send(IpcRequest::Write(
                json!({"command": ["keybind", key, format!("script-message {message}")]})
                    .to_string(),
            ));
        }

        // Ticker for position polling
        let mut poll_ticker = interval(Duration::from_millis(500));

        loop {
            tokio::select! {
                cmd = self.cmd_rx.recv() => {
                    let cmd = match cmd {
                        Some(c) => c,
                        None => break, // App dropped the sender — time to quit.
                    };
                    match cmd {
                        PlayerCmd::Play(url) => {
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["loadfile", url, "replace"]}).to_string()
                            ));
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["set_property", "pause", false]}).to_string()
                            ));
                        }
                        PlayerCmd::SetNext(url) => {
                            // Sent as one burst, clear before append, because mpv
                            // plays a file appended to an exhausted playlist rather
                            // than queueing it. Leaving the playlist empty behind the
                            // current track for the length of a stream-URL round-trip
                            // let a late prefetch take over the audio while the app
                            // still believed it was only queueing.
                            //
                            // `playlist-clear` keeps the playing entry, so it also
                            // drops the finished entries mpv otherwise accumulates —
                            // no index arithmetic, and nothing that can hit the entry
                            // currently being played.
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["playlist-clear"]}).to_string()
                            ));
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["loadfile", url, "append"]}).to_string()
                            ));
                        }
                        PlayerCmd::ClearNext => {
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["playlist-clear"]}).to_string()
                            ));
                        }
                        PlayerCmd::TogglePause => {
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["cycle", "pause"]}).to_string()
                            ));
                        }
                        PlayerCmd::SetPaused(p) => {
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["set_property", "pause", p]}).to_string()
                            ));
                        }
                        PlayerCmd::Stop => {
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["stop"]}).to_string()
                            ));
                        }
                        PlayerCmd::SetMediaTitle(t) => {
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["set_property", "force-media-title", t]}).to_string()
                            ));
                        }
                        PlayerCmd::ChangeVolume(c) => {
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["add", "volume", c]}).to_string()
                            ));
                        }
                        PlayerCmd::SetVolume(v) => {
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["set_property", "volume", v]}).to_string()
                            ));
                        }
                        PlayerCmd::SeekAbsolute(secs) => {
                            let _ = ipc_tx.send(IpcRequest::Write(
                                json!({"command": ["seek", secs, "absolute"]}).to_string()
                            ));
                        }
                    }
                }

                _ = poll_ticker.tick() => {
                    let _ = ipc_tx.send(IpcRequest::Write(
                        json!({"command": ["get_property", "time-pos"], "request_id": 1}).to_string()
                    ));
                    let _ = ipc_tx.send(IpcRequest::Write(
                        json!({"command": ["get_property", "duration"], "request_id": 2}).to_string()
                    ));
                    let _ = ipc_tx.send(IpcRequest::Write(
                        json!({"command": ["get_property", "pause"], "request_id": 3}).to_string()
                    ));
                    let _ = ipc_tx.send(IpcRequest::Write(
                        json!({"command": ["get_property", "audio-params"], "request_id": 4}).to_string()
                    ));
                    let _ = ipc_tx.send(IpcRequest::Write(
                        json!({"command": ["get_property", "audio-codec"], "request_id": 5}).to_string()
                    ));
                    let _ = ipc_tx.send(IpcRequest::Write(
                        json!({"command": ["get_property", "volume"], "request_id": 6}).to_string()
                    ));
                }
            }
        }

        // Clean up: kill mpv and remove the socket file.
        let _ = child.kill().await;
        let _ = std::fs::remove_file(SOCKET_PATH);
    }

    async fn start_mpv(&self) -> Result<tokio::process::Child> {
        if Path::new(SOCKET_PATH).exists() {
            let _ = std::fs::remove_file(SOCKET_PATH);
        }

        let child = Command::new("mpv")
            .args([
                "--no-video",
                "--idle=yes",
                // The queue advances on `end-file`; a user's `keep-open=yes` would
                // instead pause on the last entry, stranding playback whenever the
                // next track's prefetch failed.
                "--keep-open=no",
                &format!("--input-ipc-server={SOCKET_PATH}"),
                "--really-quiet",
                "--prefetch-playlist=yes",
                "--load-scripts=no",
                "--volume-max=100", // we don't want to go over 100, default is 130
                // stream cache: survives slow/flaky connections without stutter
                "--cache=yes",
                "--demuxer-max-bytes=150MiB",
                "--demuxer-readahead-secs=60",
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()?;

        Ok(child)
    }

    async fn connect_socket(&self) -> Result<UnixStream> {
        for _ in 0..50 {
            if Path::new(SOCKET_PATH).exists()
                && let Ok(s) = UnixStream::connect(SOCKET_PATH).await
            {
                return Ok(s);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        bail!("mpv IPC socket did not appear – is mpv installed?")
    }
}

// ── IPC write loop ────────────────────────────────────────────────────────────

enum IpcRequest {
    Write(String),
}

async fn write_loop(
    mut writer: tokio::net::unix::OwnedWriteHalf,
    mut rx: mpsc::UnboundedReceiver<IpcRequest>,
) {
    while let Some(req) = rx.recv().await {
        match req {
            IpcRequest::Write(msg) => {
                let line = format!("{msg}\n");
                if writer.write_all(line.as_bytes()).await.is_err() {
                    break;
                }
            }
        }
    }
}

// ── IPC read loop ─────────────────────────────────────────────────────────────

async fn read_loop(
    reader: tokio::net::unix::OwnedReadHalf,
    event_tx: mpsc::UnboundedSender<PlayerEvent>,
) {
    let mut buf = BufReader::new(reader);
    let mut line = String::new();

    loop {
        line.clear();
        match buf.read_line(&mut line).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }

        let Ok(data) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };

        // Event messages
        if let Some(event) = data.get("event").and_then(|e| e.as_str()) {
            match event {
                "file-loaded" => {
                    let _ = event_tx.send(PlayerEvent::TrackStarted);
                }
                "end-file" => {
                    // Only advance on natural EOF; "stop" means we interrupted
                    // the file with a new loadfile command (user selected a track).
                    let reason = data.get("reason").and_then(|r| r.as_str()).unwrap_or("");
                    if reason == "eof" {
                        let _ = event_tx.send(PlayerEvent::TrackEnded);
                    }
                }
                "client-message" => {
                    if let Some(key) = data["args"][0].as_str().and_then(media_key_for_message) {
                        let _ = event_tx.send(PlayerEvent::MediaKey(key));
                    }
                }
                _ => {}
            }
            continue;
        }

        // Property response messages (request_id 1=pos, 2=dur, 3=pause)
        if let Some(req_id) = data.get("request_id").and_then(|v| v.as_u64()) {
            let value = &data["data"];
            match req_id {
                1 => {
                    if let Some(pos) = value.as_f64() {
                        let _ = event_tx.send(PlayerEvent::Position(pos));
                    }
                }
                2 => {
                    if let Some(dur) = value.as_f64() {
                        let _ = event_tx.send(PlayerEvent::Duration(dur));
                    }
                }
                3 => {
                    if let Some(paused) = value.as_bool() {
                        let _ = event_tx.send(PlayerEvent::Paused(paused));
                    }
                }
                4 => {
                    if let Some(rate) = value.get("samplerate").and_then(|v| v.as_u64()) {
                        let _ = event_tx.send(PlayerEvent::SampleRate(rate as u32));
                    }
                }
                5 => {
                    if let Some(codec) = value.as_str() {
                        let _ = event_tx.send(PlayerEvent::Codec(codec.to_owned()));
                    }
                }
                6 => {
                    if let Some(volume) = value.as_f64() {
                        let _ = event_tx.send(PlayerEvent::CurrVolume(volume.to_owned() as u8));
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bound_message_maps_back_to_its_key() {
        for (_, message, key) in MEDIA_KEY_BINDINGS {
            assert_eq!(media_key_for_message(message), Some(key));
        }
        assert_eq!(media_key_for_message("something-else"), None);
    }
}
