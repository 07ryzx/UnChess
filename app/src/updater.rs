// Pure-Rust delta byte-patch updater using Windows WinHTTP (native TLS 1.2/1.3).
// Compares 4 KB block SHA-256 hashes against the latest GitHub release and
// downloads ONLY the changed byte ranges via HTTP Range requests.

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use crate::win::wide;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UpdateChannel {
    Nightly,
    Releases,
}

impl UpdateChannel {
    pub fn label(self) -> &'static str {
        match self {
            UpdateChannel::Nightly => "nightly",
            UpdateChannel::Releases => "releases",
        }
    }

    fn path(self) -> &'static str {
        match self {
            UpdateChannel::Nightly => "/repos/07ryzx/UnChess/releases/tags/nightly",
            UpdateChannel::Releases => "/repos/07ryzx/UnChess/releases/latest",
        }
    }
}

pub const CURRENT_VERSION: &str = "2.2.0";
pub const BLOCK_SIZE: usize = 4096;
const REPO_HOST: &str = "api.github.com";

fn parse_semver(s: &str) -> (u32, u32, u32) {
    let clean = s.trim().trim_start_matches('v').split('-').next().unwrap_or("0.0.0");
    let mut parts = clean.split('.');
    let maj = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let min = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let pat = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    (maj, min, pat)
}

fn is_newer(remote: &str, local: &str) -> bool {
    parse_semver(remote) > parse_semver(local)
}

/* ---------- minimal SHA-256 (FIPS 180-4) ---------- */

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in msg.chunks_exact(64) {
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K256[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0xF) as usize] as char);
    }
    s
}

pub fn hex_decode(s: &str) -> Option<[u8; 32]> {
    let b = s.trim().as_bytes();
    if b.len() != 64 { return None; }
    let mut out = [0u8; 32];
    for i in 0..32 {
        let hi = (b[i * 2] as char).to_digit(16)?;
        let lo = (b[i * 2 + 1] as char).to_digit(16)?;
        out[i] = ((hi << 4) | lo) as u8;
    }
    Some(out)
}

/* ---------- block manifest format ---------- */
// Line 1: version=<ver> size=<bytes> block=<4096> sha256=<full_hex>
// Lines 2+: <chunk_sha256_hex>

pub struct BlockManifest {
    pub version: String,
    pub total_size: usize,
    pub block_size: usize,
    pub full_hash: [u8; 32],
    pub blocks: Vec<[u8; 32]>,
}

pub fn generate_blocks_manifest(exe_path: &Path, version: &str) -> Result<String, String> {
    let data = std::fs::read(exe_path).map_err(|e| format!("read exe: {e}"))?;
    let full = sha256(&data);
    let mut out = format!(
        "version={} size={} block={} sha256={}\n",
        version,
        data.len(),
        BLOCK_SIZE,
        hex_encode(&full)
    );
    for chunk in data.chunks(BLOCK_SIZE) {
        out.push_str(&hex_encode(&sha256(chunk)));
        out.push('\n');
    }
    Ok(out)
}

pub fn parse_blocks_manifest(text: &str) -> Option<BlockManifest> {
    let mut lines = text.lines();
    let header = lines.next()?;
    let mut version = String::new();
    let mut total_size = 0usize;
    let mut block_size = BLOCK_SIZE;
    let mut full_hash = None;
    for tok in header.split_whitespace() {
        if let Some(v) = tok.strip_prefix("version=") {
            version = v.to_string();
        } else if let Some(v) = tok.strip_prefix("size=") {
            total_size = v.parse().ok()?;
        } else if let Some(v) = tok.strip_prefix("block=") {
            block_size = v.parse().ok()?;
        } else if let Some(v) = tok.strip_prefix("sha256=") {
            full_hash = hex_decode(v);
        }
    }
    let full_hash = full_hash?;
    if total_size == 0 || block_size == 0 {
        return None;
    }
    let mut blocks = Vec::new();
    for l in lines {
        let t = l.trim();
        if t.is_empty() { continue; }
        blocks.push(hex_decode(t)?);
    }
    let expected = (total_size + block_size - 1) / block_size;
    if blocks.len() != expected {
        return None;
    }
    Some(BlockManifest { version, total_size, block_size, full_hash, blocks })
}

/* ---------- WinHTTP HTTPS client (native TLS, supports Range) ---------- */

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(agent: *const u16, access_type: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> *mut c_void;
    fn WinHttpConnect(session: *mut c_void, host: *const u16, port: u16, reserved: u32) -> *mut c_void;
    fn WinHttpOpenRequest(
        conn: *mut c_void, verb: *const u16, obj: *const u16, ver: *const u16,
        ref_: *const u16, accept: *const *const u16, flags: u32,
    ) -> *mut c_void;
    fn WinHttpSendRequest(
        req: *mut c_void, headers: *const u16, headers_len: u32,
        opt: *mut c_void, opt_len: u32, total_len: u32, ctx: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(req: *mut c_void, reserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(
        req: *mut c_void, info_level: u32, name: *const u16,
        buf: *mut c_void, buf_len: *mut u32, index: *mut u32,
    ) -> i32;
    fn WinHttpQueryDataAvailable(req: *mut c_void, bytes_avail: *mut u32) -> i32;
    fn WinHttpReadData(req: *mut c_void, buf: *mut c_void, to_read: u32, read: *mut u32) -> i32;
    fn WinHttpCloseHandle(h: *mut c_void) -> i32;
}

const WINHTTP_FLAG_SECURE: u32 = 0x00800000;
const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x20000000;

fn parse_https_url(url: &str) -> Option<(String, u16, String)> {
    let rest = url.strip_prefix("https://")?;
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match host_port.find(':') {
        Some(i) => (&host_port[..i], host_port[i + 1..].parse::<u16>().ok()?),
        None => (host_port, 443),
    };
    Some((host.to_string(), port, path.to_string()))
}

fn http_get(url: &str, range: Option<(usize, usize)>) -> Result<(u32, Vec<u8>), String> {
    let (host, port, path) = parse_https_url(url).ok_or_else(|| "invalid URL".to_string())?;
    unsafe {
        let sess = WinHttpOpen(wide("UnChess-Updater/2.2").as_ptr(), 0, null_mut(), null_mut(), 0);
        if sess.is_null() { return Err("WinHttpOpen failed".into()); }
        let conn = WinHttpConnect(sess, wide(&host).as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(sess);
            return Err("WinHttpConnect failed".into());
        }
        let req = WinHttpOpenRequest(
            conn,
            wide("GET").as_ptr(),
            wide(&path).as_ptr(),
            null_mut(),
            null_mut(),
            null_mut(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(sess);
            return Err("WinHttpOpenRequest failed".into());
        }

        let mut hdrs = String::from("Accept: application/vnd.github+json\r\nUser-Agent: UnChess-Updater/2.2\r\nX-GitHub-Api-Version: 2022-11-28\r\n");
        if let Some((start, end)) = range {
            hdrs.push_str(&format!("Range: bytes={start}-{end}\r\n"));
        }
        let hw = wide(&hdrs);
        let ok = WinHttpSendRequest(req, hw.as_ptr(), (hw.len() - 1) as u32, null_mut(), 0, 0, 0);
        if ok == 0 || WinHttpReceiveResponse(req, null_mut()) == 0 {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(sess);
            return Err("network request failed".into());
        }

        let mut status: u32 = 0;
        let mut slen: u32 = 4;
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null_mut(),
            &mut status as *mut _ as *mut c_void,
            &mut slen,
            null_mut(),
        );

        let mut out = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                break;
            }
            let mut buf = vec![0u8; avail as usize];
            let mut got: u32 = 0;
            if WinHttpReadData(req, buf.as_mut_ptr() as *mut c_void, avail, &mut got) == 0 || got == 0 {
                break;
            }
            out.extend_from_slice(&buf[..got as usize]);
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(sess);
        Ok((status, out))
    }
}

/* ---------- GitHub release JSON extraction ---------- */

fn find_asset_url(json: &str, asset_name: &str) -> Option<String> {
    let needle = format!("\"name\":\"{asset_name}\"");
    let needle_sp = format!("\"name\": \"{asset_name}\"");
    let start = json.find(&needle).or_else(|| json.find(&needle_sp))?;
    let tail = &json[start..];
    let key = "\"browser_download_url\"";
    let ki = tail.find(key)? + key.len();
    let rest = tail[ki..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn find_tag(json: &str) -> Option<String> {
    let key = "\"tag_name\"";
    let ki = json.find(key)? + key.len();
    let rest = json[ki..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/* ---------- Delta update flow ---------- */

pub enum UpdateResult {
    UpToDate(String),
    Patched { version: String, changed_bytes: usize, total_bytes: usize },
    Failed(String),
}

pub fn check_and_apply_delta(channel: UpdateChannel) -> UpdateResult {
    let paths: [&str; 2] = match channel {
        UpdateChannel::Nightly => [UpdateChannel::Nightly.path(), UpdateChannel::Releases.path()],
        UpdateChannel::Releases => [UpdateChannel::Releases.path(), UpdateChannel::Nightly.path()],
    };
    let mut last_err = String::from("no release found");
    let mut body = Vec::new();
    let mut ok = false;
    for path in paths {
        let api_url = format!("https://{REPO_HOST}{path}");
        match http_get(&api_url, None) {
            Ok((200, b)) => { body = b; ok = true; break; }
            Ok((st, _)) => { last_err = format!("GitHub HTTP {st}"); }
            Err(e) => { last_err = e; }
        }
    }
    if !ok {
        return UpdateResult::Failed(last_err);
    }
    let json = String::from_utf8_lossy(&body);
    let remote_tag = find_tag(&json).unwrap_or_default();
    let remote_ver = remote_tag.trim_start_matches('v').to_string();

    let Some(blocks_url) = find_asset_url(&json, "UnChess.blocks") else {
        let cur_ver = CURRENT_VERSION;
        if remote_ver.is_empty() || !is_newer(&remote_ver, cur_ver) {
            return UpdateResult::UpToDate(cur_ver.to_string());
        }
        return UpdateResult::Failed(format!("v{remote_ver} found (no delta manifest)"));
    };
    let Some(exe_url) = find_asset_url(&json, "UnChess.exe") else {
        return UpdateResult::Failed("release missing UnChess.exe".into());
    };

    let (bst, bbody) = match http_get(&blocks_url, None) {
        Ok(r) => r,
        Err(e) => return UpdateResult::Failed(e),
    };
    if bst != 200 {
        return UpdateResult::Failed(format!("blocks HTTP {bst}"));
    }
    let Some(manifest) = parse_blocks_manifest(&String::from_utf8_lossy(&bbody)) else {
        return UpdateResult::Failed("invalid delta manifest".into());
    };

    // Never downgrade a newer or equal local build with an older GitHub release
    if !is_newer(&manifest.version, CURRENT_VERSION) {
        return UpdateResult::UpToDate(CURRENT_VERSION.to_string());
    }

    let Ok(exe_path) = std::env::current_exe() else {
        return UpdateResult::Failed("cannot resolve exe path".into());
    };
    let local_bytes = match std::fs::read(&exe_path) {
        Ok(d) => d,
        Err(e) => return UpdateResult::Failed(format!("read local exe: {e}")),
    };

    // Fast path: full SHA-256 already matches
    if sha256(&local_bytes) == manifest.full_hash {
        return UpdateResult::UpToDate(manifest.version);
    }

    // Identify ONLY changed 4 KB blocks
    let bs = manifest.block_size;
    let mut new_buf = vec![0u8; manifest.total_size];
    let mut changed_ranges: Vec<(usize, usize)> = Vec::new();

    for (i, expected_hash) in manifest.blocks.iter().enumerate() {
        let start = i * bs;
        let end = ((i + 1) * bs).min(manifest.total_size);
        let unchanged = end <= local_bytes.len() && sha256(&local_bytes[start..end]) == *expected_hash;
        if unchanged {
            new_buf[start..end].copy_from_slice(&local_bytes[start..end]);
        } else {
            // Coalesce contiguous changed blocks into one Range request
            if let Some(last) = changed_ranges.last_mut() {
                if last.1 + 1 == start {
                    last.1 = end - 1;
                    continue;
                }
            }
            changed_ranges.push((start, end - 1));
        }
    }

    // Download ONLY the changed byte ranges
    let mut changed_bytes = 0usize;
    for (s, e) in changed_ranges {
        let expected_len = e - s + 1;
        let (st, chunk) = match http_get(&exe_url, Some((s, e))) {
            Ok(r) => r,
            Err(err) => return UpdateResult::Failed(format!("delta fetch: {err}")),
        };
        if (st != 206 && st != 200) || chunk.len() < expected_len {
            return UpdateResult::Failed(format!("range HTTP {st}"));
        }
        let slice = if st == 200 { &chunk[s..=e] } else { &chunk[..expected_len] };
        new_buf[s..=e].copy_from_slice(slice);
        changed_bytes += expected_len;
    }

    // Verify assembled binary integrity
    if sha256(&new_buf) != manifest.full_hash {
        return UpdateResult::Failed("patched hash mismatch".into());
    }

    // Atomic Windows exe swap (rename running exe -> .old, move .new -> exe)
    let new_path: PathBuf = exe_path.with_extension("exe.new");
    let old_path: PathBuf = exe_path.with_extension("exe.old");
    if let Err(e) = std::fs::write(&new_path, &new_buf) {
        return UpdateResult::Failed(format!("write patch: {e}"));
    }
    let _ = std::fs::remove_file(&old_path);
    if let Err(e) = std::fs::rename(&exe_path, &old_path) {
        let _ = std::fs::remove_file(&new_path);
        return UpdateResult::Failed(format!("swap old: {e}"));
    }
    if let Err(e) = std::fs::rename(&new_path, &exe_path) {
        let _ = std::fs::rename(&old_path, &exe_path);
        return UpdateResult::Failed(format!("swap new: {e}"));
    }

    UpdateResult::Patched {
        version: manifest.version,
        changed_bytes,
        total_bytes: manifest.total_size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vector() {
        assert_eq!(
            hex_encode(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn blocks_manifest_roundtrip() {
        let tmp = std::env::temp_dir().join("unchess_blk_test.bin");
        std::fs::write(&tmp, vec![42u8; 10_000]).unwrap();
        let text = generate_blocks_manifest(&tmp, "2.1.0").unwrap();
        let _ = std::fs::remove_file(&tmp);
        let parsed = parse_blocks_manifest(&text).unwrap();
        assert_eq!(parsed.version, "2.1.0");
        assert_eq!(parsed.total_size, 10_000);
        assert_eq!(parsed.blocks.len(), 3);
    }
}
