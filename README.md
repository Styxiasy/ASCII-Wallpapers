<div align="center">

# ASCII Wallpapers

**Animated ASCII-art and pixel-art wallpapers, generated live in Rust.**

60 handcrafted scenes, procedural music and ambience, an image-to-ASCII studio,
video export and desktop wallpaper sync — all in one lightweight native app.

[![Build](https://github.com/Styxiasy/ASCII-Wallpapers/actions/workflows/build.yml/badge.svg)](https://github.com/Styxiasy/ASCII-Wallpapers/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/Styxiasy/ASCII-Wallpapers?label=release)](https://github.com/Styxiasy/ASCII-Wallpapers/releases/latest)
[![License](https://img.shields.io/github/license/Styxiasy/ASCII-Wallpapers)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.80%2B-orange?logo=rust&logoColor=white)](https://www.rust-lang.org)

<img src="docs/ui-0.png" alt="ASCII Wallpapers main window" width="100%">

</div>

## Highlights

- **60 animated wallpapers** (31 calm, 29 energetic). Every scene is a pure
  function of position and time, so motion is smooth at any resolution and any
  frame rate.
- **Two render styles**: **ASCII Art** (coloured glyph cells) and **Pixel Art**
  (crisp low-resolution blocks). Press `P` to switch at any time; the choice
  saves automatically and applies to the preview, exports and wallpapers.
- **Pixel Art mode** samples every scene on a low-resolution art grid, snaps
  colours to a palette with optional ordered dithering, and draws square blocks
  in three sizes (Fine, Classic, Chunky).
- **Six character sets** (Detail, Classic, Minimal, Binary, Bubbles, Shade),
  **six colour modes** (Scene, Mono, Phosphor, Amber, Ice, Vapor) and live
  brightness, contrast and speed controls.
- **Generated soundtrack**: seven procedural music tracks. Calm scenes get
  dreamy pads, bells and slow arpeggios; energetic scenes get synth bass, arps,
  leads and drums. Pixel Art mode switches automatically to **Pixel Quest**, a
  chiptune track with pulse-wave leads, triangle bass and noise drums. Tracks
  are synthesised live; no audio files are downloaded or bundled.
- **Scene ambience**: nine background sound beds (wind, ocean, rain, night,
  fire, space, city, forest, none) follow the selected scene, or can be chosen
  by hand.
- **Audio mixer**: change the track at any time, set music volume, ambience
  volume and master volume, or mute everything.
- **Own image to ASCII or pixel art**: load a PNG, JPG or BMP and convert it
  into the same style, with invert and living-motion options. Use it as the
  wallpaper and export it like any scene.
- **Video export**: save any scene or your converted image as a video. Pick
  the resolution (720p, 1080p, 1440p, 4K), frame rate (24, 30 or 60 fps),
  frame count, JPEG quality and file name. AVI (MJPEG) export is built in;
  MP4 (H.264) export works when `ffmpeg` is on `PATH`.
- **Set as wallpaper**: render the current scene or converted image to a
  PNG at the chosen export resolution and apply it as the desktop wallpaper
  directly from the app. An **AUTO FOLLOW SCENE** toggle re-applies the
  wallpaper whenever the scene or its parameters change (debounced). Works on
  Windows, macOS and Linux without unsafe code.
- **Built to stay light**: a frame-rate cap, optional half-resolution preview,
  a single reusable pixel buffer per frame and Eco mode (5 FPS while another
  window has focus) keep CPU use low during games and other work.
- **Hardened by design**: fully offline, no unsafe code
  (`#![forbid(unsafe_code)]`), allowlisted image formats, strict size and
  dimension limits, sanitised export names and clamped settings. See
  [SECURITY.md](SECURITY.md).

## Pixel Art mode

<div align="center">
<img src="docs/ui-pixel.png" alt="Pixel Art mode in the app" width="100%">
</div>

Pixel Art mode reuses the same scene fields on a small art grid, so every scene
works in both styles. Each art pixel gets one colour, which is quantised to the
selected palette with a 4x4 Bayer dither pattern, then painted as a square
block. No new scenes are needed; switch style, palette, block size and dither
from the **SCENE** tab.

| Palette | Look | Best for |
|---|---|---|
| **Scene 125** | Automatic 5 levels per channel from the scene colours | Clean, bright pixel art of any scene |
| **PICO-8** | 16-colour fantasy console palette | Arcades, shooters, neon scenes |
| **Sweetie 16** | 16-colour pastel palette | Circuits, skies, soft gradients |
| **Game Boy** | 4 shades of green | Retro handheld mood |
| **Vapor Dream** | 16-colour neon dusk palette | Cities, space, synthwave |

<div align="center">

| Scene 125 · Aurora Veil | PICO-8 · Arcade Rush | Sweetie 16 · Cyber Circuit |
|:---:|:---:|:---:|
| ![Aurora Veil in Scene 125](docs/pixel-0.png) | ![Arcade Rush in PICO-8](docs/pixel-36.png) | ![Cyber Circuit in Sweetie 16](docs/pixel-34.png) |
| **Vapor Dream · Midnight City** | **Game Boy · Winter & Spring Falls** | **Vapor Dream · Dreamcore Sparkler** |
| ![Midnight City in Vapor Dream](docs/pixel-25.png) | ![Winter & Spring Falls in Game Boy](docs/pixel-30.png) | ![Dreamcore Sparkler in Vapor Dream](docs/pixel-29.png) |

</div>

## Scene gallery

| | | |
|:---:|:---:|:---:|
| ![Cloud Drift](docs/scene-4.png) | ![Warp Drive](docs/scene-32.png) | ![Neon Rain](docs/scene-33.png) |
| ![Cyber Circuit](docs/scene-34.png) | ![Laser Horizon](docs/scene-35.png) | ![Arcade Rush](docs/scene-36.png) |
| ![Pulse Rings](docs/scene-46.png) | ![Dreamcore Sparkler](docs/scene-29.png) | ![Winter & Spring Falls](docs/scene-30.png) |
| ![Nebula Bloom](docs/scene-7.png) | ![Midnight City](docs/scene-25.png) | ![Equalizer Wall](docs/scene-42.png) |
| ![Black Hole](docs/scene-58.png) | ![Aurora Veil](docs/scene-0.png) | ![Bioluminescent Bay](docs/scene-10.png) |

All scenes at a glance:

![Contact sheet of all scenes](docs/contact-sheet.png)

## What's new

- **Pixel Art render mode**: five palettes, ordered dithering, three block
  sizes, and full support in the preview, image studio, video export and
  wallpaper output. Toggle with `P`.
- **Pixel Quest**: a seventh generated track, written in a chiptune style with
  pulse-wave leads, triangle bass and noise drums, selected automatically in
  Pixel Art mode.
- **Denser glyph grid**: every ASCII scene is drawn on a 7x8 cell grid (a
  trimmed 8x8 glyph), about 28% more cells on screen, and the default **Detail**
  character set is sorted by real glyph ink so brightness steps stay even.
- **Richer scenes**: **Dreamcore Sparkler** and **Winter & Spring Falls** plus
  extra detail in 20 older scenes (clouds, water, boats, balloons, birds,
  skylines, neon signs, rain, steam, lasers, circuit traces, chess pieces, lava
  and space scenery).

## Download

Windows builds are attached to the
[latest release](https://github.com/Styxiasy/ASCII-Wallpapers/releases/latest):

- `ASCII-Wallpapers-v1.6.0-windows-x64.zip` (portable app, no installer)
- `SHA256SUMS.txt` — verify the download against this file

On Windows, the app plays music and ambience through the default audio output
device. On other platforms, the preview, export and image studio work the
same; audio output is enabled for Windows and macOS builds. Linux and macOS
binaries can be built from source with the commands below.

## Run from source

Requirements: a recent stable Rust toolchain (`rustc` 1.80 or newer). On
Linux, install the window system libraries first:

```sh
sudo apt-get install -y libx11-dev libxkbcommon-dev
```

Then run the app:

```sh
cargo run --release
```

Tests:

```sh
cargo test --release
```

## Headless CLI

The same binary can render images without opening a window. These modes are
used by CI as a smoke test and to generate the screenshots in this README.

```sh
# contact sheet of every scene -> PNG
cargo run --release -- --contact-sheet docs/contact-sheet.png

# one scene -> PNG : --render <scene index> <out.png> [width] [height] [time]
cargo run --release -- --render 25 docs/scene-25.png 960 540 6.0

# one pixel-art scene -> PNG :
# --pixel <scene> <out.png> [width] [height] [time] [palette] [size]
# palette: scene, pico, sweetie, gameboy, vapor (or 0-4)
# size: fine, classic, chunky (or 0-2)
cargo run --release -- --pixel 36 docs/pixel-36.png 960 540 6.0 pico classic

# one UI still -> PNG : --ui <tab 0-4> <out.png> [pixel [palette] [scene]]
cargo run --release -- --ui 0 docs/ui-0.png
cargo run --release -- --ui 0 docs/ui-pixel.png pixel vapor 36

# convert an image to ASCII art PNG : --image-to-ascii <input> <output> [width] [height]
cargo run --release -- --image-to-ascii photo.png ascii.png 1280 720

# convert a video to ASCII art frames : --video-to-ascii <input> <output_dir> [width] [height] [fps]
cargo run --release -- --video-to-ascii clip.mp4 frames 1280 720 30
```

## Using the app

| Area | What it does |
|---|---|
| **Library** (left) | All scenes with a mood marker. Scroll with the mouse wheel or click a scene. `CUSTOM IMAGE` switches to your converted picture. |
| **Preview** (centre) | Live wallpaper with a caption strip showing scene, mood, render style, active music track and ambience. |
| **SCENE** tab | Render style (ASCII Art / Pixel Art), character set, colour mode, pixel palette, pixel size, ordered dither, brightness, contrast, motion speed, CRT scanlines, freeze, and `SURPRISE ME`. |
| **Wallpaper** | `SET AS WALLPAPER` renders the current frame to a PNG and applies it as the desktop background. `AUTO FOLLOW SCENE` re-applies it on scene or parameter changes. |
| **EXPORT** tab | Resolution, frame rate, format, frame count (`-100`, `-30`, `+30`, `+100`), JPEG quality, file name, output folder. `EXPORT VIDEO` runs in the background with a progress bar and a cancel button. |
| **AUDIO** tab | Music track selector, auto-track-by-mood toggle, music / ambience / master volume, background sound selector, mute. |
| **IMAGE** tab | Scan a folder for pictures or type a path, click a file to convert it, set invert and living motion, then `SHOW IN PREVIEW`. |
| **PERF** tab | Max frame rate (24 / 30 / 60 / 120 FPS), preview quality (Full / Half), Eco when unfocused, parallax depth, and live render statistics. |

### Keyboard shortcuts

| Key | Action |
|---|---|
| `Left` / `Right` | Previous / next scene |
| `Space` | Freeze or resume motion |
| `M` | Mute or unmute all audio |
| `P` | Toggle ASCII Art / Pixel Art mode |
| `Esc` | Quit (saves settings) |

Settings are stored as JSON in `%APPDATA%\ASCII-Wallpapers\settings.json` on
Windows, or `$XDG_CONFIG_HOME/ascii-wallpapers/settings.json` elsewhere.

## How it is built

- **Rendering** (`src/canvas.rs`, `src/scenes/`): each scene is a small
  mathematical field returning brightness and colour for every cell of a
  7x8 pixel character grid (a trimmed 8x8 glyph). The renderer maps brightness
  to a character ramp, paints a tinted cell background and blits an 8x8 bitmap
  glyph (`font8x8`). The default Detail ramp is sorted by actual glyph ink so
  tone steps stay even.

  Pixel Art mode reuses the same scene fields on a low-resolution art grid:
  one colour per art pixel, ordered-dithered to a 5-level auto palette or a
  curated retro palette, then drawn as crisp square blocks. No GPU, shaders or
  heavy UI toolkit are involved; the window and input come from `minifb`.
- **Audio** (`src/audio/synth.rs`): a deterministic stereo synthesiser with
  polyBLEP oscillators, ADSR envelopes, one-pole filters, a 16th-note
  sequencer, scheduled drums, and procedural ambience generators. The chiptune
  track adds variable-duty pulse waves and triangle bass. The UI writes
  lock-free atomics; the audio thread reads them and smooths every change to
  avoid clicks.
- **Export** (`src/export.rs`): frames are rendered at the target resolution,
  JPEG-encoded and muxed into a RIFF AVI file with an `idx1` index, or piped
  to `ffmpeg` for H.264 MP4. Export runs on a worker thread and can be
  cancelled.
- **Image studio** (`src/image_ascii.rs`): images are validated, decoded,
  fitted to the cell aspect ratio and sampled bilinearly at any output size.
- **UI** (`src/ui.rs`, `src/panels.rs`, `src/panels_media.rs`): a compact
  immediate-mode toolkit drawn on the same pixel buffer.

### Project layout

```
src/
  main.rs          entry point and headless render modes
  app.rs           state, settings, input, preview renderer, main loop
  panels.rs        header, library, preview frame, SCENE/AUDIO/PERF tabs
  panels_media.rs  EXPORT and IMAGE tabs
  ui.rs            immediate-mode widgets
  canvas.rs        ASCII grid renderer, pixel-art renderer and colour modes
  scenes/          scene fields (calm1..calm5, eng1..eng5, season) and registry
  audio/           synthesizer and platform output
  export.rs        AVI writer and MP4 (ffmpeg) export
  wallpaper.rs     PNG render and OS wallpaper apply (Windows/macOS/Linux)
  image_ascii.rs   secure image loading and ASCII sampling
  security.rs      limits, path/name sanitising, settings file handling
  mathx.rs         noise, palettes and helpers for the scene fields
  font.rs          8x8 / 8x16 text drawing
```

Want to add a scene? See [docs/SCENES.md](docs/SCENES.md).

## Dependencies

Kept small on purpose: `minifb` (window and input), `image` (PNG/JPEG/BMP and
JPEG encoding), `font8x8` (bitmap font), `serde` / `serde_json` (settings), and
`rodio` on Windows and macOS only (audio output). Everything else is the Rust
standard library.

## License

MIT. See [LICENSE](LICENSE).
