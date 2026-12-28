# Install on your phone (SSH, no Rust build on device)

Origin repo: **https://origin.cursor.com/doruk-aydin/tmp-515682d61ebf5f49**

You need **two** prebuilt **aarch64** binaries on the phone:

| Binary | What it is |
|--------|------------|
| `bitchord-shell` | This repo — status bar + Wi‑Fi/BT settings (Origin CI tarball) |
| `bitchord` | **Native Linux** BitChord player from [TeamBitChord/BitChord](https://github.com/TeamBitChord/BitChord) — **not** Android, **not** Waydroid |

How to build/install native BitChord: **[docs/BITCHORD-NATIVE.md](./docs/BITCHORD-NATIVE.md)**

## 1. Download shell tarball (laptop)

**Automated extract** (after you have the `.tar.gz` from CI or a local build):

```bash
./scripts/fetch-bitchord-shell-install.sh --tarball ~/Downloads/bitchord-shell-aarch64.tar.gz
# → ~/bitchord-install/  (bitchord-shell, scripts/, system/)
```

**Wait for green CI on `main`**, then download from the job page it prints (Origin has no public API for job-output bytes yet):

```bash
origin auth login   # once on your laptop
./scripts/fetch-bitchord-shell-install.sh --wait-ci
# then --tarball … as above
```

**Build on your laptop** (same recipe as Origin CI; requires Docker):

```bash
./scripts/fetch-bitchord-shell-install.sh --build
```

Manual path: Origin → repo → **Settings → CI** → latest green **`build-aarch64`** → download `dist/bitchord-shell-aarch64.tar.gz`, then `--tarball` as above.

## 2. Get native `bitchord` (laptop → phone)

Build for **linuxArm64** on your machine (JDK 17, no Android SDK), or copy an existing `bitchord` binary plus its `lib/` tree if your build is relocatable.

```bash
file bitchord   # ELF 64-bit ... ARM aarch64
scp bitchord phone:/tmp/bitchord-native
# If your distribution uses a lib/ directory next to the binary, rsync that too.
```

## 3. Copy shell files to the phone

```bash
rsync -av shell-install/ phone:/tmp/bitchord-install/
```

## 4. Install over SSH (phone)

```bash
ssh phone
cd /tmp/bitchord-install
sudo BITCHORD_SHELL_BIN=/tmp/bitchord-install/bitchord-shell \
     BITCHORD_NATIVE_BIN=/tmp/bitchord-native \
     ./scripts/install-on-phone.sh
```

Shell only (testing chrome before player is ready):

```bash
sudo BITCHORD_SKIP_PLAYER=1 BITCHORD_SHELL_BIN=/tmp/bitchord-install/bitchord-shell ./scripts/install-on-phone.sh
```

Edit `/etc/bitchord/player.env` for your Wayland session (`XDG_RUNTIME_DIR`, `WAYLAND_DISPLAY`), then:

```bash
sudo systemctl enable --now bitchord-player.service bitchord-shell.service
```

## Mac music drop

`smb://PHONE/bitchord-inbox` — `sudo smbpasswd -a bitchord` once on the phone.

## Troubleshooting

### `failed to prepare transaction` / `could not find database`

Pacman has no (or stale) sync DBs yet — common on a fresh OrchardLinux flash before the first successful update.

On the phone **before** `install-on-phone.sh`:

```bash
sudo pacman -Syy
```

If that fails with mirror 404s, fix Arch Linux ARM mirrors in `/etc/pacman.d/mirrorlist` (uncomment a working `http://…/aarch64` / `$arch` line), then `-Syy` again.

If the error persists:

```bash
ls -la /var/lib/pacman/sync/    # should fill with *.db after -Syy
sudo pacman -Syyu               # full sync + upgrade (recommended once)
```

Root filesystem must be read-write: `mount | grep ' / '` — if `ro`, remount `rw` or fix the image.

The installer now runs `pacman -Sy` automatically; pull the latest `install-on-phone.sh` or run `-Syy` manually first.

| Issue | Fix |
|--------|-----|
| Wrong arch | Both binaries must be **aarch64**. |
| “missing executable bitchord” | Install native Linux build; see `docs/BITCHORD-NATIVE.md`. |
| No UI | Player is **native** `bitchord`, not an APK. Check `journalctl -u bitchord-player`. |