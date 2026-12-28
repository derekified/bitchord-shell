# BitChord Shell

**GitHub:** https://github.com/derekified/bitchord-shell  
**Origin:** https://origin.cursor.com/doruk-aydin/tmp-515682d61ebf5f49

**BitChord kiosk shell** for [OrchardLinux](https://github.com/OrchardLinux/archlinuxarm): native **Linux BitChord** ([TeamBitChord/BitChord](https://github.com/TeamBitChord/BitChord), Compose/JVM) as the fullscreen player, plus **iOS 27** chrome for Wi‑Fi, Bluetooth, and Mac→phone sync.

**Not Android / Waydroid / BitChord-PC (Electron).** Player setup: [docs/BITCHORD-NATIVE.md](./docs/BITCHORD-NATIVE.md)

See [ARCHITECTURE.md](./ARCHITECTURE.md). **Phone one-shot:** `cd ~/bitchord-shell && ./scripts/setup-phone.sh` ([INSTALL-PHONE.md](./INSTALL-PHONE.md) for details).

## Quick start (desktop preview)

```bash
sudo pacman -S --needed sdl2 mesa libglvnd wayland
cargo build --release
BITCHORD_SHELL_PREVIEW=1 ./target/release/bitchord-shell --scale=1.5
```

## OrchardLinux device

1. Install **native** `bitchord` + CI `bitchord-shell` via [INSTALL-PHONE.md](./INSTALL-PHONE.md).
2. Packages: `sdl2`, `mesa`, `wayland`, `networkmanager`, `bluez`, `samba`, `jre-openjdk` — **no** `waydroid`.

## License

MIT