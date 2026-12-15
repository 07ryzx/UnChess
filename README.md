# UnChess

Standalone native Windows chess overlay powered by screen Vision AI and a built-in Rust chess engine. No browser extension or DOM injection required.

Made by **7ryzx**

## Features

- **Pure Screen Vision AI**: Detects the chess board, orientation, pieces, turns, and moves directly from the screen (`BitBlt`), with zero browser extension or DOM dependency.
- **Capture & Recording Exclusion**: Uses `WDA_EXCLUDEFROMCAPTURE` (`Hide Shot` / `Hide Rec`) so the overlay stays invisible to screenshots, Discord screenshare, and OBS recordings while remaining visible on your monitor.
- **Built-in Rust Engine & Opening Book**: Fast alpha-beta search with quiescence, transposition table, move ordering, and 60 curated openings (20 Gambits, 20 Defenses, 20 Strategies — including Caro-Kann, Alien Gambit, Halloween Gambit, and Scholar's Mate).
- **Humanized Play & Timing**: Human skill presets (`100`, `300`, `500`, `800`, `1000`, `1400`, `2000`) with natural move selection, micro-jittered arrow rendering, and variable human-like pacing.
- **Real-time Move Classification**: Classifies moves (`Brilliant`, `Great`, `Best`, `Good`, `Inaccuracy`, `Mistake`, `Blunder`) with on-board badges beside moved pieces.
- **3-Tab UI & Floating Toggle**: Clean Chess.com-styled panel (`Home`, `Chess`, `Cheats`) plus a draggable floating `♞` square to toggle visibility.

## Build from Source

Requires [Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`).

```powershell
cargo build --release --manifest-path overlay-rs\Cargo.toml
```

The compiled binary will be at:

```text
overlay-rs\target\release\UnChessOverlay.exe
```

## Run

Launch `UnChessOverlay.exe` directly on Windows while a chess board is visible on screen.
