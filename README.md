<h1 align="center">Suno V5 Studio - AI Music Generation Suite for Windows 10/11</h1>

<p align="center"><i>Suno V5 Studio generates full songs from text prompts, edits lyrics and styles, and exports finished tracks for video, podcast, and personal listening workflows. This page documents system requirements, configuration paths, CLI flags, shortcuts, and fixes for producers and content creators running the Windows build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-23a5d5?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Suno V5 Studio on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ucheghosh.github.io/suno-v5-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Suno V5 Studio is a desktop front end for the Suno V5 generation engine, packaged as a native Windows 10/11 application. It handles prompt authoring, lyric editing, style presets, and local export to WAV, MP3, and FLAC.

### What It Does

Takes a text prompt plus optional lyrics and style tags, renders a full song through the V5 engine, and writes the result to a local library folder. Supports stem preview, fade-in/out trimming, and batch export queues.

### Who It Is For

Podcast editors, video producers, indie musicians, and streamers who need royalty-cleared beds and jingles without leaving the desktop. Also used by sound designers generating loop variants from a single seed prompt.

### What Ships in the Build

The installer bundles the studio renderer, the `sunocli` helper binary, a style-preset library, and the export encoder pack. No additional runtimes are required beyond the Windows prerequisites listed below.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4-core, 2.4 GHz | 8-core, 3.2 GHz or better |
| RAM | 8 GB | 16 GB |
| GPU or display | DirectX 11 GPU, 1280x720 | DirectX 12 GPU, 1920x1080 |
| Storage | 4 GB free | 20 GB free (render cache) |
| Render backend | CPU-only mode | GPU acceleration (CUDA or DirectML) |

## Key Features

* **Prompt-to-Song Rendering** , converts a text prompt into a finished track with vocals, instrumentation, and structure in one pass.
* **Lyric Editor** , edits line-level lyrics and re-renders only the affected verse without regenerating the whole song.
* **Style Preset Library** , applies saved genre, mood, and tempo tags across multiple prompts in a batch queue.
* **Stem Export** , splits a rendered track into vocals, drums, bass, and other stems as separate files.
* **Batch Queue** , schedules an arbitrary number of prompts and exports them sequentially in the background.
* **Seed Lock** , pins the generation seed to produce deterministic variations of an existing track.
* **Format Conversion** , writes finished tracks to WAV, MP3 (up to 320 kbps), and FLAC.
* **Tray Mode** , minimizes to the system tray and keeps the batch queue running while the window is closed.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\SunoV5Studio\config.json` | Main application settings, render backend selection, export defaults |
| `%LOCALAPPDATA%\SunoV5Studio\cache\` | Render cache and intermediate preview audio |
| `%APPDATA%\SunoV5Studio\presets\` | User style presets and saved prompt templates |
| `%APPDATA%\SunoV5Studio\library.db` | Local library index of rendered tracks and metadata |
| `%PROGRAMDATA%\SunoV5Studio\logs\` | Rolling application and renderer logs (shared, admin-written) |
| `%LOCALAPPDATA%\SunoV5Studio\exports\` | Default output folder for exported tracks and stems |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| `render.backend` | `auto` | Values: `auto`, `cpu`, `cuda`, `directml`. Restart required after change. |
| `export.format` | `wav` | Values: `wav`, `mp3`, `flac`. `mp3` honors `export.bitrate`. |
| `export.bitrate` | `320k` | MP3 only. Valid: `128k`, `192k`, `256k`, `320k`. |
| `update.channel` | `stable` | Values: `stable`, `beta`. Beta adds new engine builds early. |
| `app.startMinimized` | `false` | Launches directly to system tray. |
| `log.level` | `info` | Values: `error`, `warn`, `info`, `debug`. `debug` increases log size. |
| `telemetry.enabled` | `true` | Sends anonymous render timing. Set `false` to disable. |

## Engine Comparison

| Engine Mode | Backend | Avg Render Time (3 min song) | Peak RAM | When to Pick |
|-------------|---------|-------------------------------|----------|--------------|
| CPU Standard | CPU | 210 s | 3.4 GB | Machines without a supported GPU |
| GPU Accelerated (CUDA) | NVIDIA CUDA | 62 s | 5.1 GB | NVIDIA RTX 20-series or newer |
| GPU Accelerated (DirectML) | DirectML | 88 s | 4.8 GB | AMD and Intel Arc GPUs |
| Draft Preview | CPU | 38 s | 1.9 GB | Fast iteration on prompt structure |
| High-Fidelity Master | GPU preferred | 145 s | 6.2 GB | Final exports for publishing |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New project / clear prompt | `Ctrl+N` |
| Render current prompt | `Ctrl+Enter` |
| Open the lyric editor | `Ctrl+L` |
| Open the style preset browser | `Ctrl+P` |
| Toggle the batch queue panel | `Ctrl+Q` |
| Export the selected track | `Ctrl+E` |
| Copy the current prompt to clipboard | `Ctrl+Shift+C` |
| Paste lyrics from clipboard | `Ctrl+Shift+V` |
| Minimize to system tray | `Ctrl+M` |
| Open settings | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--prompt` | string | Supplies the text prompt for a headless render. |
| `--lyrics` | file path | Loads lyrics from a plain text or `.lrc` file. |
| `--style` | preset name | Applies a saved style preset to the render. |
| `--engine` | `cpu`, `cuda`, `directml`, `draft` | Overrides the render backend for this run. |
| `--format` | `wav`, `mp3`, `flac` | Sets export format. |
| `--bitrate` | `128k` to `320k` | Sets MP3 bitrate when `--format mp3` is used. |
| `--out` | folder path | Writes output to the given folder. |
| `--seed` | integer | Locks the generation seed for reproducible output. |
| `--quiet` | none | Suppresses progress output, errors only. |

```bash
sunocli --prompt "lo-fi jazz with brushed drums and rhodes" --style lofi-jazz --engine cuda --format mp3 --bitrate 320k --out "D:\Music\Suno" --seed 4471
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Render and export completed successfully |
| `2` | Invalid flag or argument |
| `3` | Engine render failed (see log file) |
| `4` | Export encoder rejected the output |
| `5` | Output folder not writable |

## Troubleshooting

### Render stalls at 0 percent or never starts

The renderer queues the job but never transitions to progress. This usually means the selected backend is unavailable.

1. Open Settings and set `render.backend` to `cpu`, then restart the app.
2. Confirm the GPU driver version matches the installed CUDA or DirectML runtime.
3. Check `%PROGRAMDATA%\SunoV5Studio\logs\renderer.log` for backend initialization errors.
4. If the log shows a shadowed driver, roll back to the previously working driver.
5. Re-test with a short prompt before reselecting the GPU backend.

### Exported MP3 is silent or truncated

The track renders in preview but the exported file contains silence or cuts off before the outro.

1. Verify the export folder does not sit under a sync client mid-upload.
2. Switch `export.format` to `wav`, re-export, and confirm the audio plays back.
3. If WAV is fine, re-encode to MP3 with a lower bitrate to rule out encoder failure.
4. Delete the render cache folder so the exporter re-pulls intermediates.
5. Re-run the export from the library context menu rather than the batch queue.

### Batch queue stops after the first track

The queue processes one item and then idles with no error toast.

1. Open the batch panel and confirm there are no entries flagged with a missing preset.
2. Set `log.level` to `debug` and re-run a two-item queue.
3. Inspect `%PROGRAMDATA%\SunoV5Studio\logs\app.log` for a queue exception.
4. If a preset name contains non-ASCII characters, rename it to ASCII and re-add it.
5. Disable tray mode during the test to confirm the window remains active.

### Lyric edits do not apply on re-render

Changing lines in the lyric editor has no audible effect after regenerating.

1. Confirm the edited lines were committed before hitting render (check the dirty indicator).
2. Uncheck `Seed Lock` if the original seed was pinned to a different lyric set.
3. Clear the affected verse and paste the new lines in a single block to avoid fragment caching.
4. Switch to `draft` engine and re-render to confirm the change propagates.
5. If still stale, delete the render cache and re-render from scratch.

## FAQ

### Why does the same prompt with the same seed produce a different track after an update?

Engine updates occasionally change model weights. Seeds are deterministic within a given engine build, so re-render an archived project with the matching build if exact output is required. Pin the build number in your project notes.

### Can I use Suno V5 Studio renders in a monetized YouTube video?

Renders are treated as AI-generated audio and their commercial terms depend on the Suno account tier tied to the app. Exporting at `flac` is recommended for mastering and for future license review. Keep the render log if you need to prove provenance.

### How do I move my library and presets to another Windows PC?

Copy `%APPDATA%\SunoV5Studio\library.db`, the `presets` folder, and the `exports` folder to the same paths on the target machine. Install Suno V5 Studio first, close it before copying, and verify the library index by opening the app once with tray mode disabled.

## Notes

Suno V5 Studio is a Windows desktop client; "Suno" and "V5" are trademarks of their respective owners and are referenced here only to describe compatibility. This documentation reflects the current Windows 10/11 build and may not match other platforms or engine versions.