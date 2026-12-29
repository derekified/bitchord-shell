# BitChord Shell — Architecture

`bitchord-shell` is one native Rust binary that draws the Now Playing screen, status bar, and settings with SDL2 and OpenGL ES 3.

| Part | Source | Role |
|------|--------|------|
| Renderer | `src/gfx.rs`, `shaders/` | Batched quads in iOS points (390 wide), uniform scaling, blurred-backdrop glass. |
| Text | `src/font.rs` | SF Pro Display from the BitChord repository, downloaded by `scripts/fetch-fonts.sh`. |
| Icons | `src/iconset.rs`, `src/symbols.rs` | `.deb` theme PNGs first, then SF Symbols glyphs from SF Pro, then bundled fallback icons. |
| Design tokens | `src/theme.rs`, `assets/*.json` | ios27-design-system colors, typography, spacing, and materials. |
| Now Playing | `src/ui/now_playing.rs` | Layout follows BitChord's `NowPlayingScreen` and `PlayerControls`. |
| Settings | `src/ui/settings.rs` | Wi-Fi, Bluetooth, and Music Sync. |
| Playback | `src/player/` | Symphonia decoding, SDL2 audio output, queue, lyrics. |
| System | `src/system/` | nmcli and bluetoothctl on a background thread, Samba inbox indexer. |

Shaders and tokens are compiled into the binary. Fonts live in `/usr/share/bitchord-shell/fonts` and extracted themes in `/usr/share/bitchord-shell/theme`.

## Theme assets

```bash
sudo bitchord-extract-deb-assets.sh /path/to/theme.deb
sudo systemctl restart bitchord-shell
```

## Sync

`bitchord-sync.service` runs `bitchord-shell --sync-indexer`, which moves audio, `.lrc`, and artwork from `/var/lib/bitchord/Music/Inbox` into `/var/lib/bitchord/Music/Library`. The shell also reads `~/Music` and picks up new files automatically.
