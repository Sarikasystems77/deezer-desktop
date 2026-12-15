<h1 align="center">Deezer Desktop - Music Streaming Player on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Deezer Desktop - music streaming app, playlist player, podcast client, offline library</i></p>

<p align="center"><img src="./assets/cover.png" alt="Deezer Desktop on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Setup and Launch</h2>

<p align="center">
  <a href="https://sarikasystems77.github.io/deezer-desktop/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added gapless playback for album queues, enabled by default in Settings > Playback.
* Fixed a crash when opening the Queue panel while a podcast episode was downloading.
* Improved cold start time by roughly 40 percent through deferred loading of the Lyrics view.
* Updated the bundled audio engine to a newer build with support for 24-bit FLAC output on compatible DACs.
* Removed the legacy "Discover" tab and moved its recommendations into the Home dashboard.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3.0 | 2026-03-12 | Gapless playback, faster cold start, 24-bit FLAC output |
| 2026.2.4 | 2026-02-19 | Queue panel crash fix, lyrics sync offset, HiFi badge |
| 2026.2.0 | 2026-01-28 | New Home dashboard, podcast speed control, FLAC downloads |
| 2026.1.2 | 2026-01-09 | Login token refresh fix, tray icon, keyboard shortcuts |
| 2025.12.1 | 2025-12-15 | Offline cache limits, shuffle by album, dark theme fixes |

## Core features

* Streams playlists, albums, artists, and podcasts from the Deezer catalog.
* Downloads tracks and albums for offline playback with per-playlist cache limits.
* Plays lossless FLAC and HiFi audio where the account tier and hardware allow it.
* Shows synced lyrics in the side panel with adjustable timing offset.
* Controls playback from the Windows system tray and media keys.
* Manages a persistent queue with shuffle, repeat, and "play next" ordering.
* Skips, seeks, and adjusts volume from keyboard shortcuts configured in Settings > Shortcuts.
* Restores the last session, including queue position and volume, on launch.

## Migration from previous versions

Version 2026.3.0 moves the local cache and settings from `%APPDATA%\Deezer Desktop` to `%LOCALAPPDATA%\DeezerDesktop`, so existing offline downloads are not carried over automatically. The old "Discover" tab is gone and its recommendations now appear on the Home dashboard, which changes where the "Recommended for you" shelf lives. Playback preferences such as crossfade, audio quality, and equalizer presets are preserved in the new location once you complete the import step below.

Before launching 2026.3.0 the first time, copy the contents of `%APPDATA%\Deezer Desktop` to a backup folder. On first start, the app detects the old folder and offers "Import settings from previous version" on the welcome screen; accept it, then re-download any offline albums in Settings > Storage > Offline library. If the prompt does not appear, open Settings > Advanced and choose "Import settings" to point at the backup folder.

## FAQ
​
### Why did my offline albums disappear after updating to 2026.3.0?

Version 2026.3.0 relocated the cache directory to `%LOCALAPPDATA%\DeezerDesktop`, and downloads are not moved between locations. Re-download the albums from your library, and check Settings > Storage > Cache location if you want to point the cache at a different drive.

### Where are the "Recommended for you" shelves now?

They moved from the removed Discover tab onto the Home dashboard. Scroll below "Recently played" to find them, and use the "Refresh recommendations" button in the shelf header if they look stale.

### Can I keep using the old version?
​
Yes. Installer builds for 2026.2.4 remain available on the releases page. The 2026.2.x line will stop receiving sign-in token fixes after 2026-06-30, so plan to move to 2026.3.0 before then.

### How do I enable gapless playback for an album?

It is on by default in Settings > Playback. Turn off "Gapless playback" if you prefer the older behavior where a short silence is inserted between tracks, for example when using an external mixer or recording software.

## Notes
​
Deezer is a trademark of Deezer S.A. Deezer Desktop is an independent Windows client and is not affiliated with, endorsed by, or sponsored by Deezer S.A. Catalog availability, account features, and audio quality tiers are determined by Deezer and may change independently of this app.

<!-- m:119f7dbca7 -->

