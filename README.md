<h1 align="center">Xln Audio Xo - Drum Kit Builder and Beat Sequencer for Windows 10/11</h1>

<p align="center"><i>Xln Audio Xo is a sample-based drum machine for Windows 10/11 that layers up to eight sounds per pad and sequences them into patterns. This page documents system requirements, configuration paths, engine options, keyboard bindings, and command-line flags for producers and beatmakers running the desktop build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6f42c1?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Xln Audio Xo on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://vikaduon.github.io/xln-audio-xo/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Xln Audio Xo treats a drum hit as a stack of samples rather than a single file. Each pad holds eight slots that can be blended, filtered, and enveloped independently before the summed result enters the step sequencer.

### What It Does

Xo scans a sample folder, clusters hits by similarity, and lets you drag any candidate into one of eight layer slots on a pad. Each slot gets its own filter cutoff, envelope, pan, and send level, so a kick can be a sub layer, a click layer, and a room layer playing as one voice.

### Who It Is For

Beatmakers, sound designers, and electronic producers who want to build custom kits from existing sample libraries without committing to a fixed drum ROM. It suits users who already maintain a large WAV collection and want fast auditioning and layering.

### What Ships in the Build

The Windows installer deploys the standalone application, a VST3 plugin variant for DAW hosting, the factory sample content, and a helper CLI used for batch sample indexing and preset export.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit, build 1909) | Windows 11 (64-bit, 22H2 or later) |
| CPU | Dual-core 2.0 GHz, SSE4.2 | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or display | 1280 x 800, integrated GPU | 1920 x 1080, dedicated GPU |
| Storage | 2 GB free for app and factory content | 20 GB free SSD for user sample libraries |
| Audio device | WASAPI shared mode | ASIO driver with buffer 256 samples or lower |

## Key Features

* **Eight-Slot Layering** , stack up to eight samples per pad and blend them with independent gain and pan.
* **Per-Slot Shaping** , apply filter cutoff, resonance, attack, decay, sustain, and release to each layer separately.
* **Sample Map Browser** , scans a folder, generates waveform thumbnails, and clusters similar hits for fast auditioning.
* **Step Sequencer** , program patterns up to 64 steps with per-step velocity and probability.
* **Kit Preset Export** , save a full eight-pad layout as a portable preset that references or embeds source samples.
* **VST3 Hosting** , load Xo inside a DAW and route individual pads to separate output buses.
* **Effect Chain** , insert per-pad saturation, EQ, and transient shaping before the master bus.
* **Drag-and-Drop Routing** , move samples from the browser to any slot or from a slot to the sequencer.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Xln Audio\Xo\settings.json` | Global app preferences, audio device, and UI theme |
| `%APPDATA%\Xln Audio\Xo\keybinds.json` | User-defined keyboard mapping overrides |
| `%LOCALAPPDATA%\Xln Audio\Xo\Cache` | Waveform thumbnails and sample map index cache |
| `%LOCALAPPDATA%\Xln Audio\Xo\Logs` | Rolling application logs, one file per session |
| `%PROGRAMDATA%\Xln Audio\Xo\Factory` | Factory samples and read-only kit presets shared across users |
| `%USERPROFILE%\Documents\Xln Audio\Xo\Kits` | User kit presets and exported pattern files |

| Setting | Default | Notes |
|---------|---------|-------|
| Audio backend | WASAPI | Switch to ASIO in preferences when a native driver is present |
| Buffer size | 512 samples | Lower to 128 for live input, raise on crackle |
| Sample scan folder | `Documents\Xln Audio\Xo\Kits` | Add multiple roots in the browser settings |
| Auto-start with Windows | Off | Toggle from tray menu; useful for background sample indexing |
| Update channel | Stable | Options are Stable and Beta |
| Log level | Warn | Set to Debug before filing a bug report |
| Telemetry | Off | Anonymous usage counters, opt-in only |

## Engine Comparison

| Engine | Max layers per pad | Approx. CPU per 8 pads | Round-trip latency (256 buffer) | Best for |
|--------|--------------------|------------------------|--------------------------------|----------|
| Internal standalone | 8 | 6 to 9 percent | 5.8 ms | Sketching kits without a DAW |
| VST3 in host | 8 | 4 to 7 percent (host-shared) | Depends on host buffer | Mixing Xo pads into a full arrangement |
| Sample-map preview | 1 (mono audition) | 1 to 2 percent | N/A | Fast browsing before committing a layer |
| Resampled render | 8 | 12 to 15 percent | Offline | Bouncing a kit to a flat WAV for portability |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Play or stop transport | Space |
| Toggle metronome | M |
| Add layer slot to focused pad | Shift + L |
| Delete selected layer slot | Delete |
| Cycle focus to next pad | Tab |
| Cycle focus to previous pad | Shift + Tab |
| Open sample browser | Ctrl + B |
| Save current kit preset | Ctrl + S |
| Toggle step sequencer view | Ctrl + T |
| Nudge selected step velocity up | Ctrl + Up Arrow |
| Copy focused pad to clipboard | Ctrl + C |
| Paste pad from clipboard | Ctrl + V |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--scan` | `path` | Index a sample folder and refresh the waveform cache |
| `--export-kit` | `preset.xokit` | Render a kit preset to a flattened WAV bundle |
| `--pattern` | `file.mid` | Import a MIDI pattern into the sequencer on launch |
| `--no-gui` | none | Run batch operations without opening the main window |
| `--log-level` | `debug`, `info`, `warn`, `error` | Override the settings.json log level for one session |
| `--audio-device` | device name | Force a specific WASAPI or ASIO device at startup |
| `--reset-cache` | none | Clear the local waveform and sample map cache |

```
xo-cli --scan "D:\Samples\Drums" --log-level info --export-kit "Documents\Xln Audio\Xo\Kits\Warehouse.xokit"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Invalid argument or missing required flag |
| 2 | Sample scan completed with unreadable files |
| 3 | Preset export failed, disk write or license check |
| 4 | Audio device not found or unavailable |

## Troubleshooting

### Crackling or dropouts during playback

Audio glitches appear when the buffer is too small or the wrong backend is selected.

1. Open preferences and confirm the audio backend matches your device driver.
2. Raise the buffer size from 256 to 512 samples and retest.
3. Disable the per-pad transient EQ on pads you are not actively layering.
4. Close other WASAPI applications holding an exclusive audio stream.

### Sample scan stalls at a high percentage

The indexer hangs when it hits a corrupt WAV or an unsupported format in the scan root.

1. Note the file count where the scan stops in the log at `%LOCALAPPDATA%\Xln Audio\Xo\Logs`.
2. Run `xo-cli --scan <path> --log-level debug` to surface the offending file.
3. Remove or convert the listed file to 16-bit or 24-bit PCM WAV.
4. Re-run the scan from the browser.

### VST3 plugin missing from the DAW

Xo loads as standalone but the VST3 entry does not appear in the host's plugin list.

1. Confirm `Xo.vst3` exists under the system VST3 folder, usually `C:\Program Files\Common Files\VST3`.
2. Run the host's plugin rescan or clear its plugin cache.
3. Ensure the DAW and Xo are both 64-bit builds.
4. If the host sandboxes plugins, add the Xln Audio vendor folder to the allowlist.

### Preset export fails with exit code 3

Kit export stops partway through writing the bundle.

1. Check free space on the target drive matches the sum of source sample sizes.
2. Verify the preset is not open in another Xo instance or the DAW.
3. Confirm the destination path is writable by your user account.
4. Retry export with `--log-level debug` to capture the exact write error.

## FAQ

### Can I move a kit preset to another machine without copying the whole sample library?

Yes, if the preset was saved with embedded samples. Embedded presets write a self-contained bundle next to the `.xokit` file; referenced presets store absolute paths and will show missing-file warnings on a different machine. Switch the export mode in the kit save dialog before transferring.

### How does Xo handle pads when the same sample is dragged into two different slots?

Each slot keeps its own gain, filter, and envelope state, so duplicating a sample into two slots is valid and commonly used to split a hit into a shaped top layer and a flat sub layer. The waveform cache is shared, so memory cost for the duplicated audio is zero after the first load.

### Does editing a kit preset update patterns already placed in a DAW arrangement?

Patterns hosted inside the standalone sequencer reflect preset edits immediately on save. When Xo runs as a VST3 in a DAW, the host owns the arrangement; the plugin instance reloads pad settings only when the preset is reapplied or the session is reopened.

## Notes

Xln Audio Xo is a product of Xln Audio. Windows, WASAPI, ASIO, and VST3 are trademarks of their respective owners. File paths and flag names reflect the current stable Windows build and may change in future releases.