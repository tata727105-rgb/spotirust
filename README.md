<div align="center">

# Spotirust

**A fast, native desktop Spotify client written in Rust.**

Custom glass UI · Pure-Rust audio pipeline · Offline playback · Multi-format audio export

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-1.0.2-purple.svg)](Cargo.toml)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange.svg)](https://www.rust-lang.org/)

</div>

---

## Preview

<p align="center">
  <img src="docs/screenshots/home.png" alt="Spotirust Home Screen" width="900" />
</p>

---

## Highlights

- **Native Rust Performance** — Zero Electron or browser runtime. Audio decoding, playback, UI rendering, and disk caching all run natively on Windows, Linux, and macOS.
- **Two Interface Styles** — Switch between the custom **Liquid Glass** interface (with accent-aware controls and translucent panels) and the classic **Spotify** layout, plus shareable **Themes** and custom CSS hot-reload.
- **Instant Startup & Navigation** — A stale-while-revalidate disk page cache loads your sidebar, Home feed, Liked Songs, profile, and previously visited pages immediately while refreshing silently in the background.
- **Offline Listening** — Download tracks, albums, and playlists for offline playback with live per-track download spinners, theme-colored progress badges, and a downloaded album indicator in the sidebar.
- **Pure-Rust Audio Export (10 Formats)** — Export songs, albums, and playlists directly to your folder with **zero external tools (no ffmpeg/ffprobe)**:
  - **Lossy**: Ogg Vorbis (original stream copy), MP3 (`shine-rs`), AAC ADTS (`rusty_aac`), Ogg Opus (`rusty-opus`)
  - **Lossless / Uncompressed**: FLAC, WAV, M4A / ALAC, AIFF, CAF, AU
  - Configurable **bitrate** (`128 / 192 / 256 / 320 kbps`), **sample rate** (`Original / 44.1 / 48 / 96 kHz`), and **bit depth** (`16 / 24-bit`)
  - Complete embedded metadata (`TITLE`, multi-value `ARTIST`, `ALBUM`, `ALBUMARTIST`, track/disc numbers & totals, `DATE`, `YEAR`, `LABEL`, `COPYRIGHT`)
  - High-resolution cover art embedded in supported containers plus `cover.jpg` / `cover.png` saved inside per-album/playlist subfolders
  - Zero-padded filenames matching Spotify order (`01 - Artist - Title.<ext>`, `1-01 - ...` for multi-disc releases)
  - Optional synced **`.lrc` lyrics** sidecar files
- **No Ads** — Spotirust only fetches the songs you actually ask for, so Spotify ads never get played. Works on free accounts too.
- **Lyrics & Readings** — Word- and line-synced lyrics (Spotify + LRCLIB fallback) with animated sweep, offset controls, and romanization/reading support for Japanese, Korean, and Chinese.
- **Listening Tools** — Built-in equalizer, transition/mix editor with waveform view, mini player, Spotify Connect receiver, DJ X support, local file library, and global hotkeys.
- **Multi-Language UI** — Localized in more than 30 languages.

---

## Download

<!-- downloads:start -->
<table align="center">
  <tr>
    <td align="center" valign="top" width="30%">
      <br>
      <img src="docs/downloads/windows.svg" width="60" alt=""><br>
      <strong>Windows</strong><br>
      <sub>x64 · Setup</sub><br><br>
      <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/Spotirust-1.0.0-windows-x86_64-Setup.exe"><img src="docs/downloads/download.svg" width="154" alt="Download Spotirust for Windows"></a>
      <br><br>
      <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/Spotirust-1.0.0-windows-x86_64.exe">Portable EXE</a>
    </td>
    <td align="center" valign="top" width="30%">
      <br>
      <img src="docs/downloads/macos.svg" width="60" alt=""><br>
      <strong>macOS</strong><br>
      <sub>Apple silicon &amp; Intel · 12+</sub><br><br>
      <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/Spotirust-1.0.0-macos-universal.dmg"><img src="docs/downloads/download.svg" width="154" alt="Download Spotirust for macOS (DMG)"></a>
      <br><br>
      <a href="MACOS.md#running-on-a-mac">First launch</a>
    </td>
    <td align="center" valign="top" width="40%">
      <br>
      <img src="docs/downloads/linux.svg" width="60" alt=""><br>
      <strong>Linux</strong><br>
      <sub>x86_64 · glibc 2.39+</sub><br><br>
      <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/spotirust_1.0.0_amd64.deb"><b>Ubuntu / Debian</b> · DEB</a><br>
      <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/spotirust-1.0.0-1.x86_64.rpm"><b>Fedora</b> · RPM</a><br>
      <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/spotirust-1.0.0-1-x86_64.pkg.tar.zst"><b>Arch / Manjaro</b> · PKG</a><br>
      <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/Spotirust-1.0.0-x86_64.AppImage"><b>Other distros</b> · AppImage</a>
    </td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/tata727105-rgb/spotirust/releases/tag/v1.0.0">Spotirust 1.0.0</a>
  &nbsp;·&nbsp; <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/Spotirust-1.0.0-windows-x86_64.exe">Windows Portable</a>
  &nbsp;·&nbsp; <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/Spotirust-1.0.0-macos-universal.zip">macOS ZIP</a>
  &nbsp;·&nbsp; <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/spotirust-1.0.0-linux-x86_64.tar.gz">Linux tar.gz</a>
  &nbsp;·&nbsp; <a href="https://github.com/tata727105-rgb/spotirust/releases/download/v1.0.0/SHA256SUMS.txt">SHA-256 checksums</a>
</p>
<!-- downloads:end -->

---

## Building from Source

### Prerequisites

- **Rust** toolchain (2021 edition, latest stable recommended)
- Platform audio/graphics development libraries:
  - **Windows**: MSVC build tools (no extra audio libs required)
  - **Linux**: see [LINUX.md](LINUX.md)
  - **macOS**: see [MACOS.md](MACOS.md)

### Commands

```bash
# Clone the repository
git clone https://github.com/tata727105-rgb/spotirust.git
cd spotirust

# Run in release mode
cargo run --release -p spotirust

# Build the full workspace
cargo build --locked --release --workspace

# Run unit tests
cargo test --locked --workspace
```

---

## Workspace Layout

| Crate | Responsibility |
|---|---|
| `crates/spotirust-proto` | GraphQL and protobuf protocol definitions and endpoints |
| `crates/spotirust-core` | Auth/session, Spotify clients, catalog, lyrics, canvas, DJ, downloads, tagging, and export converters |
| `crates/spotirust-audio` | Audio decoding (Ogg/FLAC/local formats), `cpal` output, equalizer, and effects |
| `crates/spotirust-player` | Background player service, queue, autoplay, prefetch, and playback decryption |
| `crates/spotirust-cli` | CLI diagnostics and live checks |
| `crates/spotirust` | Desktop application UI, controller, settings, page cache, and i18n catalogs |
| `vendor/rust-glass` | Vendored GPU-accelerated glass UI framework |

---

## Runtime Data

Spotirust stores its own local configuration, cache, and offline manifest separately from other clients:

| Platform | Path |
|---|---|
| Windows | `%LOCALAPPDATA%\spotirust` |
| Linux | `~/.local/share/spotirust` |
| macOS | `~/Library/Application Support/spotirust` |

Key files include `interface.json`, `prefs.json`, `local_files.json`, `cache/audio`, `cache/pages`, and `connect.log`. Auth tokens and session credentials are never committed or logged.

---

## Contributing

Contributions, bug reports, and feature ideas are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

---

## License

Spotirust's source code is distributed under the [MIT License](LICENSE), except where noted below.

- The PlayPlay resources in `crates/spotirust-core/src/playplay/data` are distributed under [CC BY-NC-SA 4.0](crates/spotirust-core/src/playplay/data/LICENSE); see [NOTICE.md](crates/spotirust-core/src/playplay/data/NOTICE.md).
- `vendor/rust-glass` is licensed under MIT OR Apache-2.0; see its `LICENSE-MIT` and `LICENSE-APACHE` files.
- `vendor/symphonia-codec-vorbis` is licensed under MPL-2.0; see its `LICENSE` file.
- The reading dictionaries in `crates/spotirust-core/src/readings/data` include data from IPADIC and the Unicode Unihan database; see [NOTICE.md](crates/spotirust-core/src/readings/data/NOTICE.md).
