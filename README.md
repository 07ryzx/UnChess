<div align="center">

<img src="assets/unchess.svg" alt="UnChess" width="92" />

# UnChess

**A fast, stealthy native Windows chess overlay.**  
Built in Rust, zero-console capture exclusion, persistent themes & real-time community.

![Version](https://img.shields.io/badge/version-v2.3.0-81b64c?style=flat-square&labelColor=262421)
![Website](https://img.shields.io/badge/website-7r1ft.github.io%2FUnChess-26c2a3?style=flat-square&labelColor=262421)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-769656?style=flat-square&labelColor=262421)
![Sites](https://img.shields.io/badge/sites-Chess.com%20%7C%20Lichess%20%7C%20Duolingo-456b2e?style=flat-square&labelColor=262421)
![RPC](https://img.shields.io/badge/Discord-RPC-5865F2?style=flat-square&labelColor=262421)

<br />

[Website](https://7r1ft.github.io/UnChess/) · [Docs](https://7r1ft.github.io/UnChess/docs) · [Changelog](https://7r1ft.github.io/UnChess/changelog) · [Community Forum](https://7r1ft.github.io/UnChess/community) · [Releases](https://github.com/7r1ft/UnChess/releases)

</div>

---

## Highlights

- **Multi-site Support**: Works on **Chess.com**, **Lichess.org**, and **Duolingo Chess** with automatic tab detection (`tab_ping`) and instant hide on non-chess tabs.
- **Persistent Settings & 2×3 Theme Picker**: Settings save automatically to `%LOCALAPPDATA%\UnChess\settings.tsv`. Switch themes in one click or load a custom `.json`/`.txt` theme.
- **Stealth & Hotkeys**: `WDA_EXCLUDEFROMCAPTURE (0x11)`, zero-console Win32 Toolhelp32 recorder detection, and no-focus-steal hotkeys.
- **3D Beveled Move Classification Badges**: Crisp vector badges for Brilliant, Great, Best, Excellent, Good, Book, Forced, Inaccuracy, Mistake, Blunder, Miss, and Tricky.
- **Real-time Mod API & Discord RPC**: Local HTTP endpoints for JS mods, themes, icons/thumbnails, and live status. Built-in Discord Rich Presence IPC (`1585911772148404227`).
- **Byte-Delta Auto-Updater**: Checks `nightly` or `releases` and patches only changed 4 KB SHA-256 blocks.

## Built-in Themes

| Theme | Background | Accent |
| :--- | :--- | :--- |
| **Chess** | `#24231F` | `#81B64C` |
| **Lichess** | `#161512` | `#3692E7` |
| **Duolingo** | `#131F24` | `#00CD9C` |
| **Solarized Dark** | `#002B36` | `#859900` |
| **Solarized Light** | `#FDF6E3` | `#859900` |
| **Catpuccino** | `#1E1E2E` | `#A6E3A1` |

## Hotkeys

| Key | Action |
| :--- | :--- |
| `F8` / `Insert` | Toggle overlay panel visibility |
| `F9` | Pause / resume engine arrows |
| `F10` | Instant Panic Hide |

## Local HTTP API

| Endpoint | Description |
| :--- | :--- |
| `GET /unchess-local/mods` | Enabled mods with `val`, `b1`, `b2`, `icon`, `thumb` |
| `GET /unchess-local/theme` | Active theme palette, text size, UI scale |
| `GET /unchess-local/rpc` | Discord RPC state, site, color, phase |
| `GET /unchess-local/status` | Live connection status, FEN, arrows, version, depth |

## Quick Start

1. Download `UnChess.exe` from [Releases](https://github.com/7r1ft/UnChess/releases) and launch it.
2. Load the extension:
   - **Helium / Chrome / Edge / Brave**: `chrome://extensions` → **Developer mode** → **Load unpacked** → select `ext\`.
   - **Zen / Firefox**: `about:debugging` → **This Firefox** → **Load Temporary Add-on** → select `ext-ff\manifest.json`.
3. Open a game on **Chess.com**, **Lichess.org**, or **Duolingo Chess**.

## Build from Source

```powershell
cargo test --manifest-path app\Cargo.toml
cargo build --release --manifest-path app\Cargo.toml
.\app\target\release\UnChess.exe --gen-blocks .\app\target\release\UnChess.exe .\app\target\release\UnChess.blocks
```

<div align="center">

Made by **7r1ft** · [Live Forum](https://7r1ft.github.io/UnChess/community) · [Discord (KX Team)](https://discord.gg/QCfm2bWtbw) · [Discord (7anon)](https://discord.gg/483rpFaKNR)

</div>
