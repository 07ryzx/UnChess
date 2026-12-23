# UnChess

Native Windows chess overlay (`app/` → `UnChess.exe`) paired with a **read-only, isolated-world DOM reader** (`ext/` & `ext-ff/`). Supports **Chess.com**, **Lichess.org**, and **Duolingo Chess**.

Made by **7ryzx**

## What's New in v2.1.0

- **Byte-Delta Auto-Updater (`Home` → `Check For Update`)**: Uses 4 KB SHA-256 block manifests (`UnChess.blocks`) and WinHTTP `Range` requests to download and patch **only changed bytes** instead of reinstalling full releases.
- **Supported-Tab-Only Visibility**: Mod menu, arrows, move badges, and floating button automatically hide the instant you switch to an unsupported tab or New Tab page (`tab_hidden` + stale timeout).
- **Multi-Site Support**: Works on **Chess.com**, **Lichess.org** (`cg-board` + transform parsing), and **Duolingo Chess** (`aria-label` / `alt` grid mapping).
- **True Best-Move Sorting & Stable Arrows**: Added a transposition table, bishop pair, passed pawn, and open-file rook evaluation; deterministic tie-breaking; strict best-first sorting (`#1 >= #2 >= #3`); and position-key caching so arrows never flicker/swap.
- **Redesigned UI**: Cleaner cards, live site indicator, midpoint eval bar, rank pills, and accuracy classification breakdown (`!!`, `!`, `★`, `✓`, `?!`, `?`, `??`).
- **Enhanced Stealth**: Randomized runtime window classes, empty window title, neutral mutex, board-scoped `MutationObserver`, zero DOM writes, zero `<script>` injection, `WDA_EXCLUDEFROMCAPTURE` (`0x11`), and `WS_EX_NOACTIVATE`.

## Build

```powershell
cargo build --release --manifest-path app\Cargo.toml
.\app\target\release\UnChess.exe --gen-blocks .\app\target\release\UnChess.exe .\app\target\release\UnChess.blocks
```

## Run

1. Launch `UnChess.exe` (automatically registers `com.unchess.host` for Chromium/Helium/Chrome/Brave/Edge).
2. Load the extension in your browser:
   - **Helium / Chrome / Edge / Brave**: `chrome://extensions` → **Developer mode** → **Load unpacked** → select `ext\`.
   - **Zen / Firefox**: `about:debugging` → **This Firefox** → **Load Temporary Add-on** → select `ext-ff\manifest.json`.
