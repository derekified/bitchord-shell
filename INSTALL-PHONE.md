# Install on your phone (SSH, no Rust build on device)

Use this when you are already logged into the phone over SSH. The phone only installs **pacman packages** and a **prebuilt** `bitchord-shell` binary—you do not run `cargo` on the device.

Repo: **https://origin.cursor.com/doruk-aydin/tmp-515682d61ebf5f49** (rename or mirror to GitHub if you want public releases).

## 1. Get a prebuilt `aarch64` binary (on your laptop, not the phone)

### Option A — CI artifact (recommended after you connect GitHub Actions)

Push this repo to GitHub and run the **Build aarch64 binary** workflow (`.github/workflows/build-aarch64.yml`). On an **ubuntu-24.04-arm** runner it builds natively—no cross-compile pain.

Download the artifact `bitchord-shell-aarch64.tar.gz`, then:

```bash
tar -xzf bitchord-shell-aarch64.tar.gz
# yields: bitchord-shell, scripts/, system/
```

### Option B — Copy from another machine that already built it

```bash
scp bitchord-shell phone:/tmp/bitchord-shell
```

The binary must be **ELF 64-bit ARM aarch64** (`file bitchord-shell`).

## 2. Copy install files to the phone

From your laptop (replace `phone` with IP or `ssh` config host):

```bash
# If you used the CI tarball, copy the unpacked folder; otherwise copy the repo:
rsync -av --exclude target --exclude .git \
  ./bitchord-shell/ phone:/tmp/bitchord-shell-src/

# And the binary if you scp'd it alone:
scp bitchord-shell phone:/tmp/bitchord-shell
```

## 3. Install over SSH on the phone

```bash
ssh phone
sudo pacman -Syu   # optional but recommended on OrchardLinux

cd /tmp/bitchord-shell-src
sudo BITCHORD_SHELL_BIN=/tmp/bitchord-shell ./scripts/install-on-phone.sh
```

Optional status icons from your `.deb` theme (run on laptop, then copy `status-icons/` to the phone):

```bash
./scripts/extract-deb-icons.sh /path/to/theme.deb ./status-icons
rsync -av ./status-icons/ phone:/tmp/status-icons/
ssh phone 'sudo BITCHORD_STATUS_ICONS_SRC=/tmp/status-icons ./scripts/install-on-phone.sh'
```

Skip Waydroid if you are only testing settings chrome first:

```bash
sudo BITCHORD_SKIP_WAYDROID=1 BITCHORD_SHELL_BIN=/tmp/bitchord-shell ./scripts/install-on-phone.sh
```

## 4. BitChord + Waydroid (one-time)

On the phone (still as root or with `sudo`):

1. Finish [Waydroid](https://wiki.archlinux.org/title/Waydroid) init if you have not already (`waydroid init`, install images for Arch ARM as documented for your device).
2. Install the BitChord APK into the Waydroid image (`com.music.bitchord`).
3. In BitChord → **Settings → Local library**, set:
   `/var/lib/bitchord/Music/Library`
4. Enable services if the installer skipped any:

```bash
sudo systemctl enable --now bitchord-waydroid.service bitchord-shell.service bitchord-sync.service
export SDL_VIDEODRIVER=wayland
```

## 5. Mac → phone music drop

On macOS Finder: **Go → Connect to Server** → `smb://PHONE_HOSTNAME/bitchord-inbox`  
(Create Samba password on phone: `sudo smbpasswd -a bitchord`.)

The sync service runs `bitchord-shell --sync-indexer` and moves audio from **Inbox** to **Library**.

## 6. Verify

```bash
systemctl status bitchord-shell bitchord-sync
nmcli radio wifi          # should work when NetworkManager is up
bluetoothctl show
```

Open settings on the shell: tap the **status bar** or swipe down from the top edge.

## Troubleshooting

| Issue | Fix |
|--------|-----|
| `Exec format error` | Wrong CPU binary; use aarch64 build, not x86_64. |
| Wi‑Fi list empty / error line | `sudo systemctl start NetworkManager` — lists use real `nmcli`. |
| No BitChord UI | Waydroid session + `bitchord-waydroid.service`; APK installed. |
| Black GLES window | Try `SDL_VIDEODRIVER=kmsdrm` or run under your Wayland compositor. |

## Create / mirror the GitHub repo (optional)

On a machine with `gh auth login`:

```bash
gh repo create bitchord-shell --private --source=. --remote=github --push
```

Tag a release to attach the CI tarball automatically:

```bash
git tag v0.2.0 && git push github v0.2.0
```

Then on the laptop:

```bash
gh release download -R YOUR_USER/bitchord-shell -p bitchord-shell-aarch64.tar.gz
```