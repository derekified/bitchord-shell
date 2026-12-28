# Install on your phone (SSH, no Rust on device)

Repo (Origin): **https://origin.cursor.com/doruk-aydin/tmp-515682d61ebf5f49**

You only run **pacman** and a **prebuilt aarch64 binary** on the phone. Origin CI builds the tarball on every push to `main`.

## 1. Download the build (laptop or desktop — not the phone)

### Option A — Origin CI (recommended)

1. Open the repo on Origin → **Settings → CI** (or the latest push run on `main`).
2. Open the **`build-aarch64`** job for a green run.
3. Download the job output **`dist/bitchord-shell-aarch64.tar.gz`** from the job page (Outputs / artifacts section).

From the CLI while a PR is open:

```bash
origin pr checks --watch
origin pr checks --log build-aarch64
```

Push runs show the same job under **Settings → CI**.

Unpack on your laptop:

```bash
mkdir bitchord-install && tar -xzf bitchord-shell-aarch64.tar.gz -C bitchord-install
# bitchord-install/bitchord-shell, scripts/, system/
```

### Option B — Copy a binary someone already built

```bash
file bitchord-shell   # must say: ELF 64-bit ... ARM aarch64
scp bitchord-shell phone:/tmp/bitchord-shell
```

You still need `scripts/` and `system/` from the repo or tarball for `install-on-phone.sh`.

## 2. Copy to the phone over SSH

```bash
# From unpacked tarball or git checkout:
rsync -av bitchord-install/ phone:/tmp/bitchord-install/
# or
rsync -av --exclude target --exclude .git ./ phone:/tmp/bitchord-install/
```

## 3. Install on the phone (SSH session)

```bash
ssh phone
cd /tmp/bitchord-install
sudo BITCHORD_SHELL_BIN=/tmp/bitchord-install/bitchord-shell ./scripts/install-on-phone.sh
```

Settings-only (no Waydroid yet):

```bash
sudo BITCHORD_SKIP_WAYDROID=1 BITCHORD_SHELL_BIN=/tmp/bitchord-install/bitchord-shell ./scripts/install-on-phone.sh
```

Optional status icons (extract `.deb` on laptop, rsync folder to phone):

```bash
./scripts/extract-deb-icons.sh /path/to/theme.deb ./status-icons
rsync -av ./status-icons/ phone:/tmp/status-icons/
ssh phone 'cd /tmp/bitchord-install && sudo BITCHORD_SHELL_BIN=/tmp/bitchord-install/bitchord-shell BITCHORD_STATUS_ICONS_SRC=/tmp/status-icons ./scripts/install-on-phone.sh'
```

## 4. BitChord + Waydroid

1. Complete Waydroid setup on OrchardLinux (`waydroid init`, install images per your device wiki).
2. Install BitChord APK (`com.music.bitchord`) into Waydroid.
3. In BitChord → **Local library**: `/var/lib/bitchord/Music/Library`
4. Enable services:

```bash
sudo systemctl enable --now bitchord-waydroid.service bitchord-shell.service bitchord-sync.service
export SDL_VIDEODRIVER=wayland
```

## 5. Mac → phone music

```bash
sudo smbpasswd -a bitchord   # on phone, once
```

macOS: **Finder → Connect to Server** → `smb://PHONE_HOSTNAME/bitchord-inbox`

## 6. Verify

```bash
systemctl status bitchord-shell bitchord-sync
nmcli radio wifi
bluetoothctl show
```

Tap the **status bar** or swipe down from the top to open Wi‑Fi / Bluetooth settings.

## Troubleshooting

| Issue | Fix |
|--------|-----|
| `Exec format error` | Wrong arch — use the **`build-aarch64`** CI artifact, not an x86_64 build. |
| No CI job yet | Push to `main`; config is `origin.ci.ts`. |
| Wi‑Fi list empty | `sudo systemctl start NetworkManager` — lists come from real `nmcli`. |
| No BitChord UI | Waydroid running + APK installed + `bitchord-waydroid.service`. |

## Clone repo (Origin)

```bash
git clone https://origin.cursor.com/doruk-aydin/tmp-515682d61ebf5f49.git
cd tmp-515682d61ebf5f49
```

Rename the repo in the Origin UI when you are ready (e.g. `bitchord-shell`); update clone URLs accordingly.