// Zero-dependency Discord Rich Presence IPC client over Windows named pipes.
// Connects to \\.\pipe\discord-ipc-0..9 on a background thread.
// Fails silently when Discord is closed or when RPC is toggled off.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// Set your Discord Developer Application ID here for custom branding/assets.
const DISCORD_APP_ID: &str = "1585911772148404227";

#[derive(Clone, PartialEq, Eq)]
struct RpcSnapshot {
    enabled: bool,
    details: String,
    state: String,
}

static WANTED: OnceLock<Mutex<RpcSnapshot>> = OnceLock::new();
static STARTED: OnceLock<bool> = OnceLock::new();

fn wanted() -> &'static Mutex<RpcSnapshot> {
    WANTED.get_or_init(|| {
        Mutex::new(RpcSnapshot {
            enabled: true,
            details: format!("UnChess v{}", crate::updater::CURRENT_VERSION),
            state: "Idle".into(),
        })
    })
}

pub fn update(enabled: bool, details: &str, state: &str) {
    let mut g = wanted().lock().unwrap();
    g.enabled = enabled;
    g.details = details.to_string();
    g.state = state.to_string();
}

pub fn start() {
    if STARTED.set(true).is_err() {
        return;
    }
    std::thread::Builder::new()
        .name("discord-rpc".into())
        .spawn(rpc_loop)
        .ok();
}

fn open_ipc() -> Option<File> {
    for i in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{i}");
        if let Ok(f) = OpenOptions::new().read(true).write(true).open(&path) {
            return Some(f);
        }
    }
    None
}

fn send_frame(pipe: &mut File, op: u32, payload: &str) -> std::io::Result<()> {
    let bytes = payload.as_bytes();
    let mut hdr = [0u8; 8];
    hdr[0..4].copy_from_slice(&op.to_le_bytes());
    hdr[4..8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    pipe.write_all(&hdr)?;
    pipe.write_all(bytes)?;
    pipe.flush()
}

fn read_frame(pipe: &mut File) -> std::io::Result<()> {
    let mut hdr = [0u8; 8];
    pipe.read_exact(&mut hdr)?;
    let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
    if len > 0 && len <= 65536 {
        let mut buf = vec![0u8; len];
        pipe.read_exact(&mut buf)?;
    }
    Ok(())
}

fn json_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' | '\r' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn rpc_loop() {
    let start_ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let pid = std::process::id();
    let mut pipe: Option<File> = None;
    let mut last_sent: Option<RpcSnapshot> = None;
    let mut nonce: u64 = 1;

    loop {
        let snap = wanted().lock().unwrap().clone();

        if !snap.enabled {
            if let Some(ref mut f) = pipe {
                let clear = format!(
                    r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{pid},"activity":null}},"nonce":"{nonce}"}}"#
                );
                nonce += 1;
                let _ = send_frame(f, 1, &clear);
                let _ = read_frame(f);
            }
            pipe = None;
            last_sent = Some(snap);
            std::thread::sleep(Duration::from_millis(1200));
            continue;
        }

        if pipe.is_none() {
            if let Some(mut f) = open_ipc() {
                let hs = format!(r#"{{"v":1,"client_id":"{DISCORD_APP_ID}"}}"#);
                if send_frame(&mut f, 0, &hs).is_ok() && read_frame(&mut f).is_ok() {
                    pipe = Some(f);
                    last_sent = None;
                }
            }
        }

        if let Some(ref mut f) = pipe {
            if last_sent.as_ref() != Some(&snap) {
                let d = json_esc(&snap.details);
                let st = json_esc(&snap.state);
                let act = format!(
                    r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{pid},"activity":{{"details":"{d}","state":"{st}","timestamps":{{"start":{start_ts}}}}}}},"nonce":"{nonce}"}}"#
                );
                nonce += 1;
                if send_frame(f, 1, &act).is_ok() && read_frame(f).is_ok() {
                    last_sent = Some(snap);
                } else {
                    pipe = None;
                    last_sent = None;
                }
            }
            std::thread::sleep(Duration::from_millis(1500));
        } else {
            std::thread::sleep(Duration::from_secs(8));
        }
    }
}
