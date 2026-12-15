# UnChess

Native Windows chess overlay powered by a built-in Rust chess engine, with a **read-only isolated-world DOM reader** (`extension/`) and automatic **screen Vision AI** fallback.

Made by **7ryzx**

## Architecture (Stealth & Zero Page Mutation)

- **Native Capture-Hidden Overlay (`UnChessOverlay.exe`)**: Renders arrows, move classification badges, and the 3-tab `Home` / `Chess` / `Cheats` UI in native `WS_EX_NOACTIVATE` windows protected with `WDA_EXCLUDEFROMCAPTURE` (invisible to screenshots, Discord screenshare, and OBS). Never steals browser focus.
- **Read-Only Isolated-World Reader (`extension/`)**:
  - Runs strictly in the browser's `ISOLATED` content-script world with **zero DOM mutations**, **zero injected `<script>` tags**, **zero `window` hooks**, and **zero `web_accessible_resources`**.
  - Background service worker forwards the board FEN, orientation, and last move to `127.0.0.1:47821` so Chess.com page scripts and network monitors cannot observe it.
- **Automatic Vision AI Fallback**: If the reader extension is not loaded, `UnChessOverlay.exe` automatically falls back to pure `BitBlt` screen Vision AI.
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
2. *(Recommended for 100% piece accuracy across any theme)* Load the `extension\` folder as an unpacked extension in Chrome/Edge/Brave (`chrome://extensions` → Developer mode → Load unpacked) or Firefox (`about:debugging` → Load Temporary Add-on → `extension/manifest.json`).
