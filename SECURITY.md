# Security Policy

ASCII Wallpapers is a local desktop program. It does not use the network, it
does not update itself, it does not load plugins or dynamic libraries, and it
contains no `unsafe` code (`#![forbid(unsafe_code)]` in `src/main.rs`).

## How the app is hardened

All external input is treated as untrusted and validated in `src/security.rs`:

- **Image import**
  - Extension allowlist: `.png`, `.jpg`, `.jpeg`, `.bmp` only.
  - File size cap: 64 MB. The file is read through a limited reader, and the
    limit is checked again after reading.
  - Decoded format must be PNG, JPEG or BMP (detected from the bytes, not only
    from the extension).
  - Dimension caps: maximum side 8192 px, maximum 40,000,000 pixels. The
    header is checked before decoding to reject decompression bombs.
  - No path is created, executed or opened for writing from image data.
- **Export**
  - Output resolution, frame rate, frame count and JPEG quality come from
    fixed ranges and preset lists; all values are clamped.
  - File names are sanitised to ASCII letters, digits, space, `-`, `_`, `.`
    with a length cap. Path separators and leading dots are removed, so an
    export cannot leave the chosen folder. The extension is forced to `.avi`
    or `.mp4`.
  - MP4 export starts `ffmpeg` directly (no shell), with fixed arguments,
    from `PATH`, and only when the user picks MP4. No user text is passed to
    a command line.
- **Settings file**
  - Read with a 64 KB limit and parsed as JSON. Every field is clamped to its
    valid range after loading (`Settings::clamped`), so a tampered settings
    file cannot crash the app or force extreme values.
  - Written atomically (temporary file then rename) in the user config folder.
- **Display and rendering**
  - Scene selection, character ramps and colour modes are index-clamped. The
    renderer never indexes outside its buffers; all pixel writes are bounded
    by the current buffer size.
  - Headless modes and CLI arguments parse numbers with fallbacks and clamp
    indices.
- **Supply chain**
  - Dependencies are deliberately few (see `README.md`). `Cargo.lock` is
    committed so builds are reproducible.
  - The CI workflow runs `cargo test` and a RustSec `cargo audit` check on
    every push.
  - Release binaries are built by GitHub Actions from tagged source and
    shipped with a SHA256 checksum file.

## Limits of these protections

No desktop program can promise to stop every attack. This project keeps its
attack surface small and enforces the limits above, but the security of a
running system also depends on the operating system, the Rust toolchain,
drivers, and the dependencies listed in `Cargo.lock`. Keep Windows and your
graphics and audio drivers up to date, and prefer binaries downloaded from
the official release page and checked against `SHA256SUMS.txt`.

## Reporting a problem

Please open a private report through GitHub Security Advisories on this
repository ("Security" tab, "Report a vulnerability"). Include the app
version, steps to reproduce and, if possible, the file that triggers the
problem. Do not attach personal data.
