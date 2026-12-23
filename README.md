# UnChess

Native Windows chess overlay (`app/` → `UnChess.exe`) paired with a **read-only, isolated-world DOM reader** (`ext/` & `ext-ff/`). Supports **Chess.com**, **Lichess.org**, and **Duolingo Chess**.

Made by **7r1ft**

See [Releases / Pre-releases](https://github.com/7r1ft/UnChess/releases) for changelogs and downloads.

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
