<div align="center">
  <img src="docs/logo.png" alt="Stukach Logo" width="260" />

  <h1>Stukach</h1>

  <p>
    Lightweight native Windows auto-clicker and macro automation tool written in Rust using direct Win32 APIs (<code>windows-sys</code>), with zero .NET/Electron runtime dependencies, zero Windows Registry writes, and portable opt-in configuration. Proshe skazat, ne dlya shconarei pozornih, a poryadochnih arestantov.
  </p>

  <p>
    <img src="https://img.shields.io/badge/License-GPL--2.0--only-blue.svg" alt="License: GPL-2.0-only" />
    <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6.svg" alt="Platform: Windows" />
  </p>
</div>

---

## Screenshots

<!-- Replace the placeholder paths below with screenshots after publishing to GitHub -->
| Single Point (Advanced) | Multi-Point (Advanced) |
| :---: | :---: |
| ![Single Point Advanced](docs/screenshots/single-advanced.png) | ![Multi-Point Advanced](docs/screenshots/multi-advanced.png) |

---

## Features

### Single Point & Single Advanced
- **Click Interval**: Fixed (`hours / mins / secs / ms`) or randomized range (`Random between` in **ms**).
- **Mouse Options & Repeat**: Left / Right / Middle mouse button, Single / Double click, fixed repeat count or repeat until stopped.
- **Cursor Position & Anchored Offset**: Click at current cursor location or picked coordinates (`X, Y` via live magnifying HUD), plus optional `Offset +/- N px` jitter (anchors initial cursor position on start so the cursor never drifts away).
- **Hold-to-Click**: Trigger clicks only while the bound hotkey is physically held down.
- **Pixel Color Trigger**:
  - `Off`
  - `Wait until color` (polls target pixel until it matches `#RRGGBB` within `Tol 0..255`)
  - `Click while match` (only clicks while target pixel matches)
  - `Click if different` (only clicks when target pixel differs)

### Multi-Point & Multi Advanced
- **Multi-Step Sequence & Checkboxes**: Enable/disable individual steps in the list without deleting them; reorder, edit, highlight (`Highlight`), or preview-jump (`Jump`) to any step.
- **Macro Actions**: `Single`, `Double`, `Hold` (press for `N ms`), `Drag` (`X, Y -> X2, Y2` smoothly over `Dur ms`), `Scroll Up`, `Scroll Down`, and keyboard `Key` press.
- **Macro Recorder (`Record`)**: Captures real clicks, holds (`>= 180 ms`), drags (`> 8 px`), mouse wheel scrolls, and keystrokes with delays into the step list.
- **Per-Point Pixel Color Trigger**: Independent trigger mode (`Wait color`, `Only if match`, `Skip if match`), coordinates, `#RRGGBB`, `Tol`, and optional wait timeout (`Max ms`) per step.
- **Window Binding (`Pick Win`)**: Binds step coordinates and pixel trigger coordinates relative to a target window's client area (resolved across restarts via `.exe`, window class, and title).
- **Profiles (`Save... / Load...`)**: Save and load Multi-Point macro profiles as `.ini` files.

### Timing, Hotkeys & Ergonomics
- **Flexible Hotkeys**: Bind keyboard keys, modifiers (`Ctrl / Shift / Alt + Key`), or mouse buttons (`LMB`, `RMB`, `MMB`, `X1`, `X2`).
- **Start Delay & Time Limits**: Fixed/random startup delay; auto-stop after fixed/random duration (`sec / min / hr`), `HH:MM–HH:MM` schedule (including overnight ranges), or `Work / Pause` cycles.
- **Minimize to Tray & Status Bar**: Minimizes to the system tray with status tooltip and right-click menu; live status bar and built-in `[?]` quick guide.
- **No Registry Pollution**: Settings are never written to the Windows Registry. Simply create an empty `config.ini` next to `Stukach.exe` if you want automatic persistence.

---

## Download & Build from Source

Prebuilt binaries are published on the [**Releases**](https://github.com/sakszsz/Stukach/releases) page and built automatically from source via [GitHub Actions](.github/workflows/release.yml).

### Build locally with Rust

Prerequisites:
- Windows 10 / 11 (`x86_64`)
- Rust toolchain **`stable-x86_64-pc-windows-gnu`** (installable via [rustup](https://rustup.rs/))

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu

cargo +stable-x86_64-pc-windows-gnu test --locked
cargo +stable-x86_64-pc-windows-gnu build --release --locked
```

The compiled executable will be at `target/release/Stukach.exe`.

---

## Antivirus & Windows SmartScreen Notice

Because `Stukach.exe` is an unsigned open-source automation utility written with low-level Win32 APIs, **Windows Defender / SmartScreen** or third-party heuristics may occasionally flag it as suspicious. Every sensitive Win32 API imported by `Stukach.exe` serves a specific user-facing feature:

| Win32 API | Why Stukach uses it |
| :--- | :--- |
| `SetWindowsHookExW` (`WH_KEYBOARD_LL`, `WH_MOUSE_LL`), `CallNextHookEx`, `UnhookWindowsHookEx` | Listens for your chosen global Start/Stop hotkey (including mouse buttons and Hold-to-Click) and captures actions while `Record` or `Pick` mode is active. |
| `SendInput`, `SetCursorPos`, `GetAsyncKeyState` | Dispatches synthesized mouse clicks, holds, drags, wheel scrolls, and keystrokes, and checks held hotkey modifiers (`Ctrl`/`Shift`/`Alt`). |
| `GetDC`, `GetPixel`, `ReleaseDC` | Reads the RGB color of the configured screen pixel for `Pixel color trigger` and the color picker HUD. |
| `OpenProcess` (`PROCESS_QUERY_LIMITED_INFORMATION`), `QueryFullProcessImageNameW` | Reads only the executable filename (e.g., `game.exe`) of a window chosen via `Pick Win` so `Window binding` can relocate that window reliably. |

No telemetry, network calls, or Windows Registry writes exist in the codebase. If you prefer maximum assurance, inspect the source code and compile `Stukach.exe` locally with `cargo build --release`, or verify release hashes produced directly by GitHub Actions.

---

## Inspired by

- [**AlphaClicker**](https://github.com/robiot/AlphaClicker) by `robiot` (GPL-2.0) — original hotkey-driven Windows autoclicker inspiration.
- **OP Auto Clicker** — clean two-mode Single / Multi-Point tab layout ergonomics.

## Development Note

Parts of this project were created with AI-assisted development tools, then reviewed, compiled, and verified against native Win32 APIs.

## License

Licensed under the [**GNU General Public License v2.0**](LICENSE) (`GPL-2.0-only`).
