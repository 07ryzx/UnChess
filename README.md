# UnChess

Native Windows chess overlay powered by a built-in Rust chess engine and a **read-only, isolated-world DOM reader** (`extension/`). Uses zero Vision AI and zero screen capture.

Made by **7ryzx**

## Architecture (Hidden from Chess.com)

- **Native Capture-Hidden Overlay (`UnChessOverlay.exe`)**: Renders arrows, move classification badges, and the 3-tab `Home` / `Chess` / `Cheats` UI in native `WS_EX_NOACTIVATE` windows protected with `WDA_EXCLUDEFROMCAPTURE` (invisible to screenshots, Discord screenshare, and OBS). Never steals browser focus.
- **Read-Only Isolated-World Reader (`extension/`)**:
  - Runs strictly in the browser's `ISOLATED` content-script world with **zero DOM mutations**, **zero injected `<script>` tags**, **zero `window` hooks**, and **zero `web_accessible_resources`**.
  - Background worker forwards the board FEN, orientation, and last move to `127.0.0.1:47821` so Chess.com page scripts and tab network monitors cannot observe it.
- **Engine, Book & Humanization**: Built-in Rust alpha-beta engine, 60 curated openings (20 Gambits, 20 Defenses, 20 Strategies), Human Elo presets (`100`–`2000`), position-adaptive pacing, and real-time move classification.

## Build from Source

Requires [Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`).

```powershell
cargo build --release --manifest-path overlay-rs\Cargo.toml
```

Binary output:

```text
overlay-rs\target\release\UnChessOverlay.exe
```

## Run

1. Launch `UnChessOverlay.exe`.
2. Load the reader extension in your browser:
   - **Zen / Firefox**: `about:debugging` → **This Firefox** → **Load Temporary Add-on** → select `extension-firefox\manifest.json`.
   - **Chrome / Edge / Brave**: `chrome://extensions` → **Developer mode** → **Load unpacked** → select `extension\`.
