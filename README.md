<p align="center">
  <a href="https://github.com/yoshik08/cadence/releases/latest"><img src="docs/readme/hero.svg" width="100%" alt="Cadence, a Spotify client in pure Rust. Its lyrics page lights up word by word: No Electron underneath, no browser in disguise. One file, twenty-two megabytes, and nothing to install"></a>
</p>

<h1 align="center">Cadence</h1>

<p align="center">
  <a href="https://github.com/yoshik08/cadence/releases/latest"><img alt="Latest version" src="https://img.shields.io/github/v/release/yoshik08/cadence?label=version&style=for-the-badge&color=f5f5f7&labelColor=1c1c1e"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-f5f5f7?style=for-the-badge&labelColor=1c1c1e">
  <img alt="Pure Rust" src="https://img.shields.io/badge/made%20with-Rust-f5f5f7?style=for-the-badge&labelColor=1c1c1e">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-f5f5f7?style=for-the-badge&labelColor=1c1c1e"></a>
</p>

<p align="center">
  <a href="https://github.com/yoshik08/cadence/releases/latest"><b>Download for Windows</b></a>
  &nbsp;·&nbsp;
  <a href="#get-started">Get started</a>
  &nbsp;·&nbsp;
  <a href="#features">Features</a>
  &nbsp;·&nbsp;
  <a href="#faq">FAQ</a>
  &nbsp;·&nbsp;
  <a href="#build-from-source">Build from source</a>
</p>

**Cadence is a lightweight Spotify desktop client for Windows, written entirely in Rust.** No Electron, no Chromium, no webview: a native Slint UI rendered with OpenGL, streaming through [librespot](https://github.com/librespot-org/librespot), and library browsing through the Spotify Web API.

It plays your Spotify library at 320 kbps with gapless playback and loudness normalisation, acts as a Spotify Connect device, and uses about **55–70 MB of RAM while playing** (as little as 25 MB in a small window), several times less than the official Spotify desktop app.

<p align="center">
  <img src="docs/readme/not.svg" width="100%" alt="Crossed out one after another: Electron, Chromium, a webview, an installer, ads, telemetry. What stays: just Rust, and your music">
</p>

<table>
  <tr><td><b>Platform</b></td><td>Windows 10 and 11</td></tr>
  <tr><td><b>Price</b></td><td>Free and MIT-licensed. No ads, no telemetry</td></tr>
  <tr><td><b>Needs</b></td><td>Spotify Premium, and a free Spotify developer app of your own (the setup card walks you through it in about 2 minutes)</td></tr>
  <tr><td><b>Download</b></td><td>One <code>cadence.exe</code>, about 22 MB. No installer, no dependencies</td></tr>
  <tr><td><b>Updates</b></td><td>From Settings > Updates, only when you click</td></tr>
  <tr><td><b>Latest</b></td><td><a href="https://github.com/yoshik08/cadence/releases/latest">1.6.1</a></td></tr>
</table>

## Why Cadence

|  | Cadence | Official Spotify app |
| --- | --- | --- |
| RAM while playing | ~55–70 MB | ~300–500 MB |
| Download size | ~22 MB | ~100 MB+ |
| UI stack | Native Slint (OpenGL, vsync) | Electron / Chromium |
| Startup | Under 1 s | Several seconds |
| Playback | 320 kbps, gapless, normalisation | 320 kbps |
| Spotify Connect device | Yes | Yes |
| Lyrics | Yes (synced) | Yes |

<p align="center">
  <img src="docs/readme/weight.svg" width="100%" alt="Memory while playing: Cadence 55 to 70 MB, the official app about 300 to 500 MB. Download: Cadence 22 MB, the official app more than 100 MB">
</p>

How Cadence's numbers were measured is under [Memory](#memory).

## Features

### Lyrics that keep up

<p align="center">
  <img src="docs/screenshots/lyrics.webp" width="100%" alt="Cadence's lyrics page: the cover on the left with the player under it, the lyrics on the right, the current line lit up to the letter that is being sung">
</p>

- A lyrics page in the yoshik.xyz design. Songs with word timings (NetEase, or KuGou through lrcmux) light up word by word; the rest fall back to Spotify's synced lines, then LRCLIB and others
- A Now Playing side panel with big cover art, a like button and a lyrics card tinted with the album's colour
- With no lyrics found, the lyrics page centres the player instead
- **Karaoke:** press **K** on the lyrics page, and a song with word timings turns into a stage

<p align="center">
  <img src="docs/readme/karaoke.svg" width="100%" alt="Karaoke mode: big words, one at a time">
</p>

<sub>The lyrics page is a real screenshot, the moving pictures are drawn in Cadence's own type and colours. The song and its cover are made up.</sub>

### Playback

- Spotify Connect device named "Cadence": pick it from any Spotify app, or play from Cadence itself
- Queue with Play next and Add to queue, drag to reorder, remove, clear. It resumes where you left off after a restart
- Shuffle (Random or Fewer repeats) and repeat off / all / one, remembered
- Audio follows the Windows default device, so Bluetooth headphones connected later just work. Or pin a device
- 96 / 160 / 320 kbps, gapless, optional volume normalisation (Quiet / Normal / Loud), mono, 6-band equalizer
- Podcasts: show pages, follow, resume, mark played, 0.5x to 2x speed without pitch change
- Local files (MP3, FLAC, WAV, AAC, M4A, Ogg) from folders you choose, played through the same queue
- Sleep timer with fade-out, including "end of this track"

### Library and browsing

- Home with Recently played, your playlists, Liked Songs, albums, new releases from artists you follow and podcasts. Reorder or hide sections
- Your Library with tabs, search and sort, and a sidebar with filter, pinned playlists and Cadence-local folders
- Playlist pages: edit name, description and cover, public / private, collaborative, delete, sortable columns (remembered), duplicate finder, add songs from search, CSV export
- Album, artist (popular tracks, discography filters, follow, your liked songs) and podcast pages
- Search across songs, artists, albums, playlists, podcasts and episodes with a top result, Show all and search history. Paste a Spotify link anywhere (Ctrl+V) to open it
- Right-click menus everywhere, and back / forward with Alt+arrows or the mouse side buttons

### At home in Windows

- Media keys, the Windows media flyout (shows Cadence with its icon) and taskbar thumbnail buttons
- Tray icon with playback controls and an audio output switcher, close to tray, start with Windows
- Global hotkeys: Ctrl+Alt+Space / Right / Left / L (like) / C (copy "Artist - Title")
- Mini player (always on top), optional track-change notifications and media-key overlay, pause on lock or when Bluetooth disconnects

## Get started

1. **Download** `cadence.exe` from the [latest release](https://github.com/yoshik08/cadence/releases/latest) and run it. There is nothing to install.
2. **Create your Spotify app.** Cadence uses your own Spotify developer app for your library (PKCE, no client secret). The first launch shows a setup card with these steps:
   1. Click **Open Spotify Dashboard** and log in. Your account needs Premium to create an app.
   2. Click **Create app**. Name and description can be anything (the description is required). Leave Website blank.
   3. Under **Redirect URIs**, paste `http://127.0.0.1:8888/callback` and click **Add**. It must show in the list before you save, and still read `127.0.0.1` (not `localhost`) after saving.
   4. Tick **Web API**, accept the Developer Terms, and click **Save**.
   5. Open the app's **Settings**, copy the **Client ID**, paste it into Cadence and click **Continue**.
3. **Approve twice.** Cadence opens your browser for your library, playlists and search (the Web API), then for streaming (librespot's own sign-in, which Spotify treats as a separate grant). Both are one-time.

Spotify ends the Web API sign-in 6 months after you first approve it. Cadence warns two weeks ahead, and **Settings > Re-authorize** renews it while keeping your Client ID. Anyone else who should use your app has to be added under **User Management** in the dashboard (see [Limits](#limits)). To use a different app later, go to **Settings > Account > Change Client ID**: your current sign-in stays until the new one succeeds.

### Updating

**Settings > Updates** shows your version and, when a newer release exists, **Update now** (downloads, installs and restarts) or **Update on next restart**. Cadence checks once per launch and never downloads anything until you click. Updates replace only the program file, so your Client ID, both sign-ins, settings and caches are kept. Replacing `cadence.exe` by hand keeps them too.

Updating from 1.4 asks for nothing. Updating from 1.3 or older asks for the library approval once, because 1.4 added permissions.

### Signing out

**Settings > Account > Sign out** removes Cadence's two sign-ins from this PC and quits. The next start asks you to approve again. Your Client ID and settings stay.

## FAQ

<details>
<summary><b>Do I need Spotify Premium?</b></summary>

Yes. librespot only streams for Premium accounts, and creating the Spotify developer app also needs Premium.

</details>

<details>
<summary><b>Why do I need my own Spotify developer app?</b></summary>

Cadence talks to the Spotify Web API with your own Client ID (PKCE, no secret), so your library access belongs to you. New Spotify apps start in Development Mode, which limits them to a short list of users. See [Limits](#limits).

</details>

<details>
<summary><b>Why does it open my browser twice?</b></summary>

Spotify treats your library (the Web API) and streaming (librespot) as separate grants. Each is a one-time approval.

</details>

<details>
<summary><b>Is it really that light?</b></summary>

It renders on the GPU with Slint, and most of its memory is the OpenGL driver. The figures and how they were measured are under [Memory](#memory).

</details>

<details>
<summary><b>Can I get banned?</b></summary>

librespot is an unofficial client library, and using it is against Spotify's Terms of Service. Use Cadence at your own risk.

</details>

<details>
<summary><b>Does it work on Mac or Linux?</b></summary>

No. Cadence is Windows only: it uses the Windows media flyout, tray, schannel TLS and other native APIs.

</details>

## Limits

- New Spotify apps start in Development Mode, capped to a small allowlist of users until extended quota mode is approved. The cap was 25 users, and Spotify cut it to 5 for apps created after February 2026. The app owner needs Premium.
- Development Mode also hides the track lists of playlists you don't own (the header shows and Play still works), and search returns at most 10 results per type. Spotify removed artist top tracks, recommendations, new releases, editorial playlists and audio features for new apps. Cadence gets popular tracks through librespot when it can, and otherwise says so and shows your own top tracks for that artist.
- Not available to apps: Lossless, downloads, Jam, Canvas, friends activity, user search and editing your Spotify profile. Playlist folders in Cadence are local to your PC and labelled that way.

## Privacy and safety

- Your library index, search history, local files and podcast progress live in a local SQLite database next to your settings.
- Caches (`audio`, `art`, `lyrics`, `api`) are each size-capped and pruned oldest-first at startup. **Settings > Storage** shows and clears them.
- Besides Spotify, Cadence talks only to lyrics providers (LRCLIB, lrcmux, which includes KuGou, and NetEase) and to GitHub for the update check. It has no analytics or telemetry.
- Cadence checks for updates once per launch and downloads nothing until you click.

## Memory

Cadence renders on the GPU (OpenGL via Slint femtovg, vsync on), which trades some memory for frames paced to the display. Measured on 2026-11-08, release build, 1500×900 window, 180 Hz display:

| State | Private working set | CPU |
| --- | --- | --- |
| Lyrics page closed | 53 MB | about 1% of a core |
| Lyrics page open | about 66 MB | 10% |
| Karaoke (personal build) | about 64 MB | 42%, at a steady 180 fps |

Playback, release build, 10 minutes with the library open and a playlist playing (9 tracks, 100% DPI, 1200×780 window, measured with `scripts\measure.ps1` on 2026-11-08): private working set min 17.4 MB, avg 25.2 MB, max 28.1 MB, final 23.3 MB; peak commit 31.5 MB; peak 21 threads. Both runs were flat over time, with no growth across track changes. Most of the baseline is the OpenGL driver.

To measure it yourself, start a track with the library open, then run:

```
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\measure.ps1 -Minutes 10
```

It attaches to the running app. In Task Manager, read the "Memory (active private working set)" column, not "Working set".

## Build from source

Needs Rust stable (edition 2024, so a recent toolchain) and Visual Studio 2022 Build Tools with the "Desktop development with C++" workload. No OpenSSL, cmake or NASM: TLS is the Windows native stack (schannel).

```
cargo build --release
target\release\cadence.exe
```

Keep `Cargo.lock`. `cargo update` pulls a `vergen` release that breaks `librespot-core`'s build script. If that happens, restore it with `cargo update -p vergen --precise 9.0.6`.

Two librespot crates are vendored with small, marked patches (`vendor/*/CADENCE_PATCH.md`): queue editing for the local client, and local files at any sample rate in more formats.

Karaoke mode is in every build: the **Karaoke** button on the lyrics page (or **K**) switches to the stage view for any song with word-timed lyrics. A personal build can add Apple Music syllable timings: `cargo build --release --features karaoke` with an Apple Music media-user-token (see `src/apple.rs`).

### Development switches

`cargo build --features smoke` adds a PNG snapshot writer. These environment variables help with testing. `CADENCE_SMOKE`, `CADENCE_OFFLINE` and `CADENCE_DEMO` never sign in or touch the network:

- `CADENCE_SMOKE=1` opens an inactive window, writes a snapshot to `CADENCE_SNAPSHOT` (default `smoke.png`) after about 1.5 s, and exits.
- `CADENCE_OFFLINE=1` opens an inactive window and keeps running until closed, for measuring idle memory.
- `CADENCE_DEMO=1` shows the lyrics page for one track with a simulated clock and no Spotify session. `scripts/demo.sh` drives it and writes snapshots.
- `CADENCE_MEM=1` logs the working set every 5 s to `cadence.log` (Settings > Open log folder).
- `CADENCE_RODIO=1` uses librespot's own audio output instead of Cadence's (it doesn't follow device changes).

## Credits

- Streaming: [librespot](https://github.com/librespot-org/librespot). UI: [Slint](https://slint.dev)
- Fonts: Bricolage Grotesque, Geist and JetBrains Mono, under the [SIL Open Font License](assets/fonts/OFL.txt)
- Icon by [Icons8](https://icons8.com)

## Legal

Cadence is released under the [MIT License](LICENSE). It isn't affiliated with or endorsed by Spotify.

librespot is an unofficial client library, and using it is against Spotify's Terms of Service, so use Cadence at your own risk.
