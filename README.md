<div align="center">

<img src="assets/unchess.svg" alt="UnChess" width="88" />

# UnChess

**A native Windows chess overlay that stays out of your way.**  
Written in Rust, zero-console stealth, one small exe.

![Version](https://img.shields.io/badge/version-v2.2.9-81b64c?style=flat-square&labelColor=262421)
![Stars](https://img.shields.io/github/stars/7r1ft/UnChess?style=flat-square&color=81b64c&labelColor=262421)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-769656?style=flat-square&labelColor=262421)
![Sites](https://img.shields.io/badge/sites-Chess.com%20%7C%20Lichess%20%7C%20Duolingo-456b2e?style=flat-square&labelColor=262421)
![RPC](https://img.shields.io/badge/Discord-RPC-5865F2?style=flat-square&labelColor=262421)

<br />

[Website](https://7r1ft.github.io/UnChess/) · [Docs](https://7r1ft.github.io/UnChess/docs) · [Changelog](https://7r1ft.github.io/UnChess/changelog) · [Community](https://7r1ft.github.io/UnChess/community) · [Releases](https://github.com/7r1ft/UnChess/releases)

</div>

---

## Overview

UnChess pairs a lightweight native Win32/GDI+ Rust overlay (`UnChess.exe`) with a read-only, isolated-world browser extension (`ext/` for Chromium/Helium and `ext-ff/` for Firefox/Zen).

- **Multi-site**: Works on **Chess.com**, **Lichess.org**, and **Duolingo Chess** — shows only on active supported tabs.
- **Built-in Themes & Settings**: `Chess`, `Lichess`, `Duolingo`, `Solarized Dark`, `Solarized Light`, `Catpuccino`, plus custom theme loading, text size, interface size, and Discord RPC toggle.
- **Capture Stealth**: `WDA_EXCLUDEFROMCAPTURE` exclusion + zero-console Win32 Toolhelp32 recorder detection.
- **Mod Scripting API**: Load custom `.js` mods with persistent config screens, icons, thumbnails, and local HTTP endpoints.
- **Byte-Delta Auto-Updater**: Checks `nightly` or `releases` and patches only changed 4 KB SHA-256 blocks.

See [Releases / Pre-releases](https://github.com/7r1ft/UnChess/releases) and [Changelog](https://7r1ft.github.io/UnChess/changelog) for release notes and downloads.

## Build

```powershell
cargo build --release --manifest-path app\Cargo.toml
.\app\target\release\UnChess.exe --gen-blocks .\app\target\release\UnChess.exe .\app\target\release\UnChess.blocks
```

## Run

1. Launch `UnChess.exe` (registers native bridge for Chromium/Helium/Chrome/Brave/Edge).
2. Load the extension:
   - **Helium / Chrome / Edge / Brave**: `chrome://extensions` → **Developer mode** → **Load unpacked** → select `ext\`.
   - **Zen / Firefox**: `about:debugging` → **This Firefox** → **Load Temporary Add-on** → select `ext-ff\manifest.json`.

<div align="center">

Made by **7r1ft** · [Discord (KX Team)](https://discord.gg/QCfm2bWtbw) · [Discord (7anon)](https://discord.gg/483rpFaKNR)

</div>
