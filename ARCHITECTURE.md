# BitChord Shell — Architecture

Single-purpose **OrchardLinux** (Arch Linux ARM) mobile shell: the device boots into **native Linux BitChord** (Compose Desktop / JVM from [TeamBitChord/BitChord](https://github.com/TeamBitChord/BitChord)) as the only music UI, plus a thin **iOS 27 Liquid Glass** chrome layer for status bar, Wi‑Fi, Bluetooth, and Mac→phone sync.

**Not in scope:** Android APK, Waydroid, or [BitChord-PC](https://github.com/TeamBitChord/BitChord-PC) (Electron). See [docs/BITCHORD-NATIVE.md](./docs/BITCHORD-NATIVE.md).

## Stack overview

```mermaid
flowchart TB
  subgraph hw [iPhone class hardware]
    KMS[KMS / DRM]
    WL[Wayland compositor]
    SND[ALSA / PipeWire]
  end

  subgraph player [Native Linux BitChord]
    BC[bitchord JVM/Compose fullscreen]
  end

  subgraph linux [Shell + system]
    SH[bitchord-shell GLES + SDL2]
    NM[NetworkManager / nmcli]
    BZ[BlueZ / bluetoothctl]
    SMB[Samba inbox]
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
| Music UI | **Native `bitchord`** | Fullscreen Wayland client; unmodified BitChord UI from `sharedUi`. |
| Shell chrome | `bitchord-shell` | Status bar, settings (ios27 + Liquid Glass), `.deb` status icons. |
| Display | SDL2 `wayland` / `kmsdrm` | Overlay / chrome; player is a separate fullscreen surface below or beside. |
| Network / BT / sync | nmcli, bluetoothctl, Samba | Real backends only (no mocked lists). |

## Hosting BitChord (native Linux)

1. Build or install **`bitchord`** for **linuxArm64** from the BitChord repo (no Android SDK in the build graph). Details: [docs/BITCHORD-NATIVE.md](./docs/BITCHORD-NATIVE.md).
2. `bitchord-player.service` runs `bitchord-launch-native.sh` → `bitchord --fullscreen --kiosk` with `BITCHORD_LIBRARY_PATH=/var/lib/bitchord/Music/Library`.
3. `bitchord-shell.service` runs after the player; draws status/settings chrome only.

Compositor notes:

- **Preferred:** wlroots compositor (Sway/River) or Orchard session; both player and shell are Wayland clients.
- Player owns the main fullscreen surface; shell draws a thin top strip and full-screen settings when open.
- Set `WAYLAND_DISPLAY` and `XDG_RUNTIME_DIR` in `/etc/bitchord/player.env` for the session user (see `system/bitchord-player.service`).

## Status bar assets (`.deb`)

```bash
./scripts/extract-deb-icons.sh /path/to/theme.deb ./assets/status-icons
export BITCHORD_STATUS_ICONS=$PWD/assets/status-icons
```

## Settings UI & sync

Same as before: Wi‑Fi / Bluetooth only, ios27 tokens in `src/ios27.rs`, Mac inbox at `/var/lib/bitchord/Music/Inbox`, indexer via `bitchord-shell --sync-indexer`.

## Origin CI

`origin.ci.ts` job **`build-aarch64`** produces `dist/bitchord-shell-aarch64.tar.gz` (shell only). The **BitChord player** is a separate native binary built from BitChord proper.

## Repository layout

```
bitchord-shell/
  origin.ci.ts
  docs/BITCHORD-NATIVE.md
  system/bitchord-player.service
  system/bitchord-shell.service
  scripts/bitchord-launch-native.sh
  src/ ...
```