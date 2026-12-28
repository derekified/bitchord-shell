# BitChord Shell — Architecture

Single-purpose **OrchardLinux** (Arch Linux ARM) mobile shell: the device boots into **unmodified BitChord** (`com.music.bitchord`) as the only UI, with a thin native **iOS 27 Liquid Glass** chrome layer for status bar, Wi‑Fi, Bluetooth, and Mac→phone music sync.

## Stack overview

```mermaid
flowchart TB
  subgraph hw [iPhone class hardware]
    KMS[KMS / DRM]
    WL[Wayland compositor]
    SND[ALSA / PipeWire]
  end

  subgraph android [Android userspace via Waydroid]
    BC[BitChord APK — UI untouched]
  end

  subgraph linux [Arch Linux ARM userspace]
    SH[bitchord-shell — GLES + SDL2]
    NM[NetworkManager / nmcli]
    BZ[BlueZ / bluetoothctl]
    SMB[Samba inbox share]
    SYNC[bitchord-shell --sync-indexer]
  end

  KMS --> WL
  WL --> BC
  WL --> SH
  SH --> NM
  SH --> BZ
  SMB --> SYNC
  SYNC --> BC
  BC --> SND
  BZ --> SND
```

| Layer | Component | Role |
|-------|-----------|------|
| Music UI | [BitChord](https://github.com/TeamBitChord/BitChord) | Fullscreen Compose app; **no fork or layout changes**. Point local library at `/var/lib/bitchord/Music/Library`. |
| Shell chrome | `bitchord-shell` (this repo) | Status bar (`.deb` PNGs when provided), settings views styled with [ios27-design-system](https://github.com/seunghan91/ios27-design-system) + [Liquid Glass](https://liquidglass.onemorethink.dev/docs) presets, quarter-res GLES blur for nav pills. |
| Display | SDL2 `wayland` / `kmsdrm` | Fullscreen shell client; on device, transparent/player mode leaves the framebuffer under the status strip to Waydroid. |
| Network | NetworkManager (`nmcli`) | Wi‑Fi radio, scan list, association — **no mocked SSIDs**. |
| Audio BT | BlueZ (`bluetoothctl`) | Power, discovery, pair/connect for headphones/speakers. |
| Mac sync | Samba + inbox watcher | macOS drops audio into `smb://phone/bitchord-inbox`; indexer moves files into library and bumps `.library-generation` for BitChord local scan. |

## Hosting BitChord without UI changes

BitChord ships as an **Android** application. On OrchardLinux the supported host is **Waydroid**:

1. Install BitChord APK (`com.music.bitchord`) into the Waydroid image.
2. `scripts/bitchord-launch-waydroid.sh` starts the app fullscreen (`system/bitchord-waydroid.service`).
3. `bitchord-shell` runs above (or beside) the session via Wayland (`system/bitchord-shell.service`), drawing only chrome until the user opens Settings.

There is **no SpringBoard, dock, or app grid**. Boot target is `bitchord-waydroid.service` + `bitchord-shell.service`.

Desktop preview: set `BITCHORD_SHELL_PREVIEW=1` to show a placeholder caption where the Android surface would be.

## Status bar assets (`.deb` theme)

iOS 27 **Solid Glass** (or similar) `.deb` packages ship PNG status icons. Extract with:

```bash
./scripts/extract-deb-icons.sh /path/to/theme.deb ./assets/status-icons
export BITCHORD_STATUS_ICONS=$PWD/assets/status-icons
```

`bitchord-shell` loads `wifi.png`, `cellular.png`, and `battery.png` into the glyph atlas at startup. Until a `.deb` is supplied, procedural glyphs are used.

[SFSymbols](https://github.com/Rspoon3/SFSymbols) names inform settings chrome; settings Wi‑Fi / Bluetooth tiles use baked glyphs or theme PNGs where present.

## Settings UI

Only **Wi‑Fi** and **Bluetooth** full-screen settings (plus a small root menu) are implemented:

- Typography, spacing, grouped background `#F2F2F7`, card radius 32px, green `#34C759` toggles, and link blue `#007AFF` align with ios27 tokens in `assets/ios27-colors.json` / `src/ios27.rs`.
- Nav back / Edit pills use Liquid Glass–style blurred panels (`src/render/renderer.rs`, `shaders/glass.frag`).
- Lists reflect live `nmcli` / `bluetoothctl` output; errors surface when tools are missing (development VMs without NM).

**Enter settings:** tap the status bar or swipe down from the top edge while in player mode. **Back:** glass chevron or swipe up.

## Music sync (Mac → phone)

| Path | Purpose |
|------|---------|
| `/var/lib/bitchord/Music/Inbox` | SMB export (`system/samba-inbox.conf.snippet`) — Mac mounts and copies files here. |
| `/var/lib/bitchord/Music/Library` | BitChord local library root in app settings. |
| `/var/lib/bitchord/.library-generation` | Monotonic counter written when new files land; hook or periodic scan in BitChord local library. |

`bitchord-shell --sync-indexer` runs a lightweight loop (`system/bitchord-sync.service`) promoting completed audio files from Inbox → Library.

### macOS mount example

```bash
open "smb://bitchord@phone.local/bitchord-inbox"
# Copy .flac/.m4a/.mp3 into the share; tracks appear after indexer + BitChord library rescan.
```

## Memory and performance

Same constraints as the original GLES shell: single GLES 3.0 context, quarter-resolution blur, bitmap text via `fontdue`, target **~120–180 MB** RSS alongside Waydroid (BitChord dominates total memory).

## Repository layout

```
bitchord-shell/
  ARCHITECTURE.md
  README.md
  assets/                 # ios27 token JSON, optional status-icons/
  shaders/
  scripts/                # extract-deb-icons, waydroid launch, cross-build
  system/                 # systemd + samba snippet
  src/
    main.rs               # SDL loop + --sync-indexer
    app.rs                # Player / Settings state machine
    system/               # nm, bluez, sync
    shell/                # status, settings-*, player passthrough
    render/               # GLES glass + rounded solids
```

## Reference projects

| Repo | Use |
|------|-----|
| [OrchardLinux/archlinuxarm](https://github.com/OrchardLinux/archlinuxarm) | Target rootfs, kernel, drivers |
| [TeamBitChord/BitChord](https://github.com/TeamBitChord/BitChord) | Unmodified music UI |
| [seunghan91/ios27-design-system](https://github.com/seunghan91/ios27-design-system) | Tokens for settings chrome only |
| [liquidglass.onemorethink.dev](https://liquidglass.onemorethink.dev/docs) | Blur/rim/specular behaviour |
| [Rspoon3/SFSymbols](https://github.com/Rspoon3/SFSymbols) | Symbol naming / metadata |