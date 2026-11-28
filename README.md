# Ytui-music (中文 / English bilingual, `yt-dlp` backend)

Listen to YouTube music inside your terminal with a sleek TUI.

A locally-improved version of [`sudipghimire533/ytui-music`](https://github.com/sudipghimire533/ytui-music)
**v2.0.0-beta**, on branch `i18n`. Original README preserved as [`README.upstream.md`](README.upstream.md).

> 中文说明见下方。Core paths (search / playback / favorites) are **bilingual** (English + 简体中文).

---

## What this version changes

1. **Bilingual UI — English + Chinese (中文 / 英文多语言).**
   - New shared `config::lang` module (`t`, `t1`, `t2`, `tf`, `render_named`), `Lang::{En, Zh}`.
   - **All app chrome** translated: window titles, table columns, sidebar, bottom controls,
     every `status` message, popups, **CLI** (`help`/`update`/`delete`/`info`),
     and help texts `help_message`, `about`, `info_config`, `help_keys` (+ `*.zh.txt`).
   - **`fetcher` + `config` diagnostic `eprintln!`s** are also bilingual.
   - Language selection (per process):
     1. `YTUI_MUSIC_LANG=zh|en` (also `zh-CN`, `zh-Hans`, `Chinese`, `中文`, …) **highest**,
     2. `config.json` `Constants.lang` (`"zh"` / `"en"`, default `en`),
     3. default **English**.
   - `Constants.lang` added to `config::Constants` (`#[serde(default = "default_lang")]`).
2. **`yt-dlp` search backend — no Invidious required for core use.**
   - New `fetcher::ytdlp`. `search_music` uses `yt-dlp ytsearchN`, `search_playlist`
     (YouTube `sp=EgIQAw`), `search_artist` (`sp=EgIQAg`), `get_playlist_content`,
     `get_videos_of_channel`, **`get_playlist_of_channel`**, **`get_trending_music`**.
   - `yt-dlp` preferred, falls back to `youtube-dl`. Invidious kept for leftover `send_request` paths.
   - **`Trending`** uses `yt-dlp` `trending music [region]` (approximation, not invidious `/trending`).
   - No YouTube API key; needs network access to `youtube.com`.
3. **`Trending` + `get_playlist_of_channel`** rewired to `yt-dlp`.
4. **Build fix** for current Rust: 3-line explicit `&mut (&mut (*state_ptr))...`
   (`dangerous_implicit_autorefs`); **`libmpv-sys`** needs `-L` to system libmpv.
5. **Bug fix:** `Constants.server_time_out` is now actually applied to `reqwest` timeout
   (previously read but unused; unreachable Invidious could hang).
6. **Download** still spawns `youtube-dl`; provide `yt-dlp` + `youtube-dl -> yt-dlp` symlink.

---

## Requirements

- **Rust** (edition 2021; tested **1.100.0**). `cargo`, `rustc`.
- **C/C++ toolchain** (`clang`/`gcc`, Xcode CLT on macOS) + **`pkg-config`** + `make`.
- **libmpv** (`libmpv` dev + shared library). On macOS: `brew install mpv`; on Linux
  `libmpv-dev libmpv1`; **Termux** `pkg install mpv`. **Not `libmpv`-unmaintained proof** —
  upstream notes `libmpv-rs` is unmaintained; system `libmpv` works here. The `mpv-build`
  submodule + `--features build_libmpv` (build libmpv from source) is available but **not used**.
- **mpv** runtime + **`yt-dlp`** (recommended) in `PATH`; `youtube-dl` name must resolve
  (`ln -s "$(command -v yt-dlp)" .../youtube-dl`). On macOS `brew install mpv yt-dlp`.
- **SQLite** — bundled (`rusqlite bundled`); no system sqlite needed.
- **No Crystal / Invidious / YouTube API key** for search+playback. (A reachable Invidious
  `.../api/v1` is only needed for leftover Invidious-only paths.)
- **`git submodule update --init`** (for `mpv-build` if using `build_libmpv`).

### Runtime directories (macOS defaults shown)
- Config: `~/Library/Preferences/ytui_music/` (override `YTUI_MUSIC_CONFIG_DIR`, then `YTUI_CONFIG_DIR`).
  Files `config.json`, `mpv.conf`, `storage.db3`. On Linux/`XDG`, `dirs::preference_dir()`;
  **on Termux/Android set `YTUI_MUSIC_CONFIG_DIR`.**
- Downloads: `~/Music` / `dirs::audio_dir()` or `YTUI_MUSIC_DIR`; `Downloads.path`; format `mp3`.
- Writable config dir + `mpv.conf`.

---

## Build

```bash
git clone <this-repo> ytui-music
cd ytui-music
git submodule update --init

# macOS/Homebrew libmpv:
RUSTFLAGS="-L native=/opt/homebrew/lib" \
  cargo build --workspace --release

# Linux (adjust lib path):
# RUSTFLAGS="-L native=/usr/lib/x86_64-linux-gnu" cargo build --workspace --release
```

Binary: `target/release/ytui_music`. Install e.g. `install -m755 target/release/ytui_music ~/.local/bin/`.

Optional upstream source-mpv build (not needed here):
`MPV_BUILD=mpv-build/ cargo build --all --release --features build_libmpv`.

---

## Run

```bash
ytui_music run                         # English
YTUI_MUSIC_LANG=zh ytui_music run      # 中文界面
YTUI_MUSIC_LANG=en ytui_music run      # force English
```

```bash
ytui_music help                        # CLI help (localized)
ytui_music info version
ytui_music info shortcuts              # keys
ytui_music info config                 # config location + schema
ytui_music info about
```

### `Constants.lang`
```json
{ "Constants": { "lang": "zh", "...": "..." } }
```
`YTUI_MUSIC_LANG` overrides the file. Restart after changing. (`music:`/`playlist:`/`artist:`
search prefixes, YouTube data, key names, URLs, `Youtube`, `@sudipghimire533` are not translated.)

---

## Usage

- **Search**: `/` → `music:<q>` (music only), `playlist:<q>`, `artist:<q>`, or plain `<q>`
  (all three bars) → `Enter`. `yt-dlp` `ytsearch` + YouTube filters. `music:`/`playlist:`/`artist:`
  strings configurable in `Constants.search_by_type`.
- **Navigate**: `←`/`Backspace`, `→`/`Tab`, `↑`/`↓`, `Enter`, `n`/`p` paging.
- **Play**: select music `Enter`; **`Space`** pause; `<` `>` seek (`Constants.seek_*_secs`);
  `Ctrl+n`/`Ctrl+p`; `s` shuffle; `r` repeat; volume `+`/`-`. mpv `video=no`, `ytdl-format=worst`.
- **Download**: `Ctrl+d` on music/playlist → `youtube-dl`/`yt-dlp` `--extract-audio --audio-format <fmt>`
  into `Downloads.path`; `Ctrl+Alt+C` force-quit while downloading.
- **Favorites**: `f` add / `u` remove; `Liked songs`, `My playlist`, `Following`; local SQLite.
- **Quit**: `Ctrl+C`.
- **`Trending`**: `yt-dlp` (`trending music`; `Constants.region`; approximation).
- Everything in `config.json`; `mpv.conf` for mpv; see `ytui_music info config`.

---

## Termux (Android)

**macOS binary will not run.** Build `aarch64-linux-android` (needs Android NDK + `cargo-ndk`)
or use `proot-distro`. Termux `pkg`/`dpkg`, `$PREFIX`, no systemd/`sudo`.
`pkg install rust binutils clang make pkg-config openssl sqlite ffmpeg mpv yt-dlp`
(`libmpv` via `mpv`; `RUSTFLAGS="-L $PREFIX/lib"`; `youtube-dl->yt-dlp`),
`termux-setup-storage`, set `YTUI_MUSIC_CONFIG_DIR`, `YTUI_MUSIC_DIR`, `YTUI_MUSIC_LANG`.
See discussion; native format would be **`aarch64` Termux `.deb`** or `aarch64-linux-android`
`tar`/`zip` + source. **Not verified on-device.**

---

## Project layout

- `front-end/` — TUI app `ytui_music`: `cli`, `communicator`, `ui`, **`lang` re-export**,
  `*.txt` + `*.zh.txt`; `src/ui` render/event; status/popups localized.
- `fetcher/` — data; `utils` + **`ytdlp`** + Invidious `send_request`; `Fetcher`.
- `config/` — `config`, `Constants` (`lang`…), `MpvOptions`, `Downloads`, `ShortcutKeys`, `Theme`,
  **`config::lang` i18n**, SQLite `storage`, `mpv.conf`; `YTUI_MUSIC_*`.
- `mpv-build/` — optional libmpv submodule.

## Credits / License

Original: **Sudip Ghimire** `sudipghimire533/ytui-music`, v2.0.0-beta. `mpv`, `yt-dlp`/`youtube-dl`,
`libmpv-rs`, `ratatui`, `crossterm`, `reqwest`, `tokio`, `rusqlite`, `Invidious`. **Rust.**
Open source; see [`LICENSE.txt`](LICENSE.txt). Original docs: [`README.upstream.md`](README.upstream.md).

---

## 中文简述

在终端里听 YouTube 音乐的 TUI。本版本：

- **中文 + 英文双语**。`YTUI_MUSIC_LANG=zh` 或 `config.json` `Constants.lang="zh"`；默认英文；优先级 env > 配置 > en。
  翻译覆盖界面/状态/弹窗/CLI/帮助/**fetcher+config 诊断**；不翻译 YouTube 数据、`music:` 等前缀、按键、URL。
- **搜索/播放/收藏打通**：**`yt-dlp` 后端**搜索 + `mpv`/libmpv 播放 + `youtube-dl`→`yt-dlp` 下载 + 本地 SQLite；
  **不再需要 invidious**做搜索；**不需要 YouTube API key**。需 `mpv`/libmpv + `yt-dlp` + 连 `youtube.com`。
- `Trending`=`yt-dlp` 近似热门；`get_playlist_of_channel`=`yt-dlp`。 
- 运行 `ytui_music run`；`YTUI_MUSIC_LANG=zh ytui_music run`；`/` `music:` `Enter` `Down` `Enter` `Space` `Ctrl+C`。
- 配置 `~/Library/Preferences/ytui_music`（mac）；`YTUI_MUSIC_CONFIG_DIR`/`YTUI_MUSIC_DIR`；**Termux** 见上。
