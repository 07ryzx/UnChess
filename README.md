# UnChess

Native Windows chess overlay (`app/` → `UnChess.exe`) paired with a **read-only, isolated-world DOM reader** (`ext/` & `ext-ff/`). Supports **Chess.com**, **Lichess.org**, and **Duolingo Chess**.

Made by **7r1ft**

## What's New in v2.2.0

- **Solid Non-Transparent UI & Vector Icons**: 100% opaque dark UI with Chess.com-style green pawn **UnChess** logo, `Segoe UI Variable` font stack, vector icons across tabs/toggles/header, and a **Kill UnChess** power button.
- **Live Preview**: Home tab **Preview** button shows a mini Chess.com board preview with arrows and move classification badge.
- **Mods Tab**: Filter by `All`, `Chess`, `Lichess`, or `Duolingo`. Includes built-in **Custom Texture**, **Custom Coach (.riv)** file picker, **Coords Pro**, **Sound Pack**, **Minimal Focus**, plus **Add JS Mod (`.js`)**, enable/disable toggles, config, and delete.
- **Byte-Delta Auto-Updater (`nightly` channel)**: Fixed GitHub API `User-Agent` and `07ryzx/UnChess` repo path (fixes 404). Checks `nightly` tag first with `latest` fallback and downloads only changed 4 KB blocks.
- **Stronger Engine & More Accurate Move Classification**: Added History Heuristic, Null Move Pruning, TT best-move ordering, doubled/isolated pawn evaluation, king-pair safety guard, and Book move classification (`B`) with consistent depth-7/6 horizon.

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
