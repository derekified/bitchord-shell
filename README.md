# BitChord Shell

**BitChord kiosk shell** for [OrchardLinux](https://github.com/OrchardLinux/archlinuxarm) (Arch Linux ARM): boot into the unmodified [BitChord](https://github.com/TeamBitChord/BitChord) player, with native **iOS 27** settings chrome for Wi‑Fi, Bluetooth, and Mac→phone music sync.

See [ARCHITECTURE.md](./ARCHITECTURE.md) for the full stack (Waydroid hosting, NetworkManager/BlueZ, Samba inbox, `.deb` status icons).

**Installing on a phone over SSH (no `cargo` on device):** [INSTALL-PHONE.md](./INSTALL-PHONE.md) — prebuilt **`aarch64`** tarball from **Origin CI** (`origin.ci.ts`).

## Build (desktop preview)

**Arch / ALARM:**

```bash
sudo pacman -S --needed sdl2 mesa libglvnd wayland
```

**Debian/Ubuntu VM:**

```bash
sudo apt install libsdl2-dev libegl1-mesa-dev libgles2-mesa-dev
```

```bash
cargo build --release
BITCHORD_SHELL_PREVIEW=1 ./target/release/bitchord-shell --scale=1.5
```

| Input | Action |
|--------|--------|
| Tap status bar / swipe down (top) | Open settings |
| `S` | Settings menu |
| Back chevron / swipe up | Back or return to player |
| `Esc` | Quit (dev only) |

On a real device, install `network-manager` and `bluez` so Wi‑Fi / Bluetooth lists populate from `nmcli` and `bluetoothctl` (empty states with an error line appear when they are missing).

## Extract `.deb` status bar icons

Provide your iOS 27 Solid-Glass (or similar) theme `.deb`:

```bash
chmod +x scripts/extract-deb-icons.sh
./scripts/extract-deb-icons.sh /path/to/theme.deb ./assets/status-icons
export BITCHORD_STATUS_ICONS=$PWD/assets/status-icons
./target/release/bitchord-shell
```

The script runs `ar x` and `tar -xf data.tar.*`, then copies Wi‑Fi / cellular / battery PNGs into the output directory.

## OrchardLinux device setup

### 1. Packages

```bash
sudo pacman -S --needed sdl2 mesa wayland networkmanager bluez bluez-utils samba waydroid
sudo systemctl enable --now NetworkManager bluetooth
```

### 2. BitChord via Waydroid

Install the BitChord APK into Waydroid, then:

```bash
sudo install -m755 scripts/bitchord-launch-waydroid.sh /usr/local/bin/
sudo install -m755 target/release/bitchord-shell /usr/bin/
sudo install -Dm644 system/bitchord-*.service /etc/systemd/system/
sudo install -dm755 /usr/share/bitchord-shell/status-icons
# copy extracted PNGs into /usr/share/bitchord-shell/status-icons/
sudo systemctl enable --now bitchord-waydroid.service bitchord-shell.service
```

In BitChord **Settings → Local library**, set the folder to `/var/lib/bitchord/Music/Library`.

### 3. Mac music sync (Samba inbox)

```bash
sudo useradd -r -m -d /var/lib/bitchord bitchord || true
sudo mkdir -p /var/lib/bitchord/Music/{Inbox,Library}
sudo chown -R bitchord:bitchord /var/lib/bitchord
sudo cp system/samba-inbox.conf.snippet /etc/samba/bitchord-inbox.conf
# merge into smb.conf, set smb password: sudo smbpasswd -a bitchord
sudo systemctl enable --now smb bitchord-sync.service
```

On macOS: **Finder → Go → Connect to Server** → `smb://<phone>/bitchord-inbox`, copy audio files. The sync service runs `bitchord-shell --sync-indexer` to move finished files into `Library/`.

### 4. Cross-compile (`aarch64`)

```bash
rustup target add aarch64-unknown-linux-gnu
./scripts/cross-build-aarch64.sh
```

## Environment variables

| Variable | Meaning |
|----------|---------|
| `BITCHORD_STATUS_ICONS` | Directory with `wifi.png`, `cellular.png`, `battery.png` from `.deb` |
| `BITCHORD_SHELL_PREVIEW` | `1` = show dev preview caption instead of transparent player layer |
| `BITCHORD_SYNC_INBOX` / `BITCHORD_SYNC_LIBRARY` | Override inbox sync paths |
| `SDL_VIDEODRIVER` | `wayland` (default on device) or `kmsdrm` |

## License

MIT — BitChord and vendor design resources keep their own licenses.