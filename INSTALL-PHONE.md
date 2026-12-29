# Install on your phone (SSH)

**Omarchy Mobile already running?** See [docs/OMARCHY-MOBILE.md](./docs/OMARCHY-MOBILE.md) — stop `omarchy-launch-shell` / Quickshell, then `bitchord-switch-from-omarchy`.

## Lazy mode (one command)

```bash
git clone https://github.com/derekified/bitchord-shell.git ~/bitchord-shell
cd ~/bitchord-shell
chmod +x scripts/setup-phone.sh
./scripts/setup-phone.sh --pull
```

Downloads the release tarball automatically, or **builds on the phone** if the release is not ready yet. No artifact hunting. Then installs packages, systemd units, and force-starts services.

---

# Manual steps (SSH)

## 1. Download shell tarball (laptop)

**Automated extract** (after you have the `.tar.gz` from CI or a local build):

```bash
./scripts/fetch-bitchord-shell-install.sh --tarball ~/Downloads/bitchord-shell-aarch64.tar.gz
# → ~/bitchord-shell/  (binary, scripts/, system/) — or clone the repo to ~/bitchord-shell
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

## 3. Copy shell files to the phone

Either clone on the device:

```bash
git clone https://github.com/derekified/bitchord-shell.git ~/bitchord-shell
# add prebuilt aarch64 bitchord-shell binary into that folder
```

Or rsync from your laptop:

```bash
rsync -av ~/bitchord-shell/ phone:~/bitchord-shell/
```

## 4. Put the `bitchord-shell` binary in the repo folder

**Git clone does not include the executable** — only source. From the repo root on the phone (user `tablet`, not `sudo`):

```bash
cd ~/bitchord-shell
chmod +x scripts/ensure-bitchord-shell-binary.sh
./scripts/ensure-bitchord-shell-binary.sh
```

That script will extract a local `bitchord-shell-aarch64.tar.gz`, download the [continuous-aarch64 release](https://github.com/derekified/bitchord-shell/releases/tag/continuous-aarch64), or build on-device with `BITCHORD_BUILD_ON_DEVICE=1` (needs `pacman -S rust`).

## 5. Install over SSH (phone)

```bash
cd ~/bitchord-shell
sudo BITCHORD_SHELL_BIN="$HOME/bitchord-shell/bitchord-shell" ./scripts/install-on-phone.sh
```

### `install: cannot stat '.../bitchord-shell/bitchord-shell'`

You skipped step 4 — run `./scripts/ensure-bitchord-shell-binary.sh` first until `ls -la ~/bitchord-shell/bitchord-shell` shows an executable **aarch64** file.

**Unlock the phone’s graphical session** (Wayland compositor must be running — SSH-only boot will not show UI).

Then restart:

```bash
sudo systemctl restart bitchord-shell
bitchord-doctor
```

If UI still fails, set `/etc/bitchord/player.env` to your **console login** (`id -un` on the device, not `bitchord`):

```bash
BITCHORD_SESSION_USER=yourlogin
XDG_RUNTIME_DIR=/run/user/$(id -u yourlogin)
WAYLAND_DISPLAY=wayland-0
```

Re-copy updated `scripts/` and `system/` from GitHub and re-run install, or install the launch scripts by hand and `sudo systemctl daemon-reload`.

## Mac music drop

`smb://PHONE/bitchord-inbox` — `sudo smbpasswd -a bitchord` once on the phone.

## Troubleshooting

### Installed but black screen / services failing

| Cause | What to do |
|--------|------------|
| No Wayland session | Log into OrchardLinux on the **device display**, then `sudo systemctl restart bitchord-shell`. |
| Wrong session user | `grep BITCHORD_SESSION /etc/bitchord/player.env` — must match the user who is logged into the GUI. |
| Old unit files | Pull latest repo; re-run install or copy `bitchord-shell-launch.sh` + update units. |

```bash
bitchord-doctor
journalctl -u bitchord-shell -n 40 --no-pager
```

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
| Wrong arch | The binary must be **aarch64**. |