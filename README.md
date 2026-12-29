# BitChord Shell

A native Linux music-player shell for [OrchardLinux](https://github.com/OrchardLinux/archlinuxarm). It shows a Now Playing screen modeled on [TeamBitChord/BitChord](https://github.com/TeamBitChord/BitChord) and iOS 27 style settings for Wi-Fi, Bluetooth, and Mac-to-phone music sync.

## Install on the phone

```bash
cd ~/bitchord-shell
./scripts/setup-phone.sh --pull
# without touching Arch packages:
./scripts/setup-phone.sh --pull --skip-packages
# with a theme .deb:
./scripts/setup-phone.sh --theme ~/Solid-Glass.deb
```

## Desktop preview

```bash
./scripts/fetch-fonts.sh
cargo build --release
BITCHORD_SHELL_PREVIEW=1 BITCHORD_SYNC_LIBRARY=~/Music ./target/release/bitchord-shell
```

Screenshots: `BITCHORD_SHELL_START_MODE=queue ./target/release/bitchord-shell --screenshot=out.png`. Modes: `lyrics`, `queue`, `more`, `output`, `library`, `settings`, `wifi`, `bluetooth`, `sync`, `glass`, `join`.

## Using it

- Tap or swipe down from the status bar to open Settings.
- Swipe up from the home indicator to return to Now Playing.
- Swipe right from the left edge to go back, and drag sheets down to dismiss them.
- Settings › Liquid Glass adjusts glass transparency from Fully Tinted to Ultra Clear.
- Tap the grabber above the artwork to open the library.
- Swipe left or right on the artwork to skip tracks.
- Drop songs into the `bitchord-inbox` Samba share. A `.lrc` file with the same name supplies synced lyrics; otherwise lyrics come from LRCLIB.

See [ARCHITECTURE.md](./ARCHITECTURE.md) and [INSTALL-PHONE.md](./INSTALL-PHONE.md).

## License

MIT. Design tokens are from [ios27-design-system](https://github.com/seunghan91/ios27-design-system) (MIT). Liquid Glass material values are from [liquid-glass](https://github.com/bilalgursen/liquid-glass) (MIT). Fallback icons are from Lucide (ISC).
