# UnChess

Native Windows chess overlay (`app/` → `UnChess.exe`) paired with a **read-only, isolated-world DOM reader** (`ext/` & `ext-ff/`). Zero page-DOM mutations, zero Vision AI.

Made by **[7ryzx](https://github.com/07ryzx)**

## Architecture

- **Native Overlay (`app/` → `UnChess.exe`)**:
  - Clean modular Rust codebase (`main.rs`, `ui.rs`, `chess.rs`, `openings.rs`, `win.rs`).
  - `WDA_EXCLUDEFROMCAPTURE` (`0x11`) hides arrows, badges, panel, and floating `♞` button from screenshots, Discord screenshare, and OBS.
  - `WS_EX_NOACTIVATE` + `MA_NOACTIVATE` + `DWMNCRP_DISABLED` (zero focus stealing, zero window shadows).
  - Built-in Rust alpha-beta engine, 60 openings (20 Gambits, 20 Defenses, 20 Strategies), Human Elo presets (`100`–`2000`), adaptive pacing, and real-time move classification.
- **Stealth Read-Only Reader (`ext/` for Chromium/Helium, `ext-ff/` for Firefox/Zen)**:
  - Runs in the `ISOLATED` content-script world with zero DOM writes, zero `<script>` injection, and zero `web_accessible_resources`.
  - Connects to `UnChess.exe` via Chromium Native Messaging (`com.unchess.host`) with local HTTP fallback.

## Build

```powershell
cargo build --release --manifest-path app\Cargo.toml
```

Output: `app\target\release\UnChess.exe`

## Run

1. Launch `UnChess.exe` (automatically registers `com.unchess.host` for Chromium/Helium/Chrome/Brave/Edge).
2. Load the extension in your browser:
   - **Helium / Chrome / Edge / Brave**: `chrome://extensions` → **Developer mode** → **Load unpacked** → select `ext\`.
   - **Zen / Firefox**: `about:debugging` → **This Firefox** → **Load Temporary Add-on** → select `ext-ff\manifest.json`.

## License

MIT (c) 2026 [7ryzx](https://github.com/07ryzx). Free to use, modify, and sell; keep the copyright notice.
