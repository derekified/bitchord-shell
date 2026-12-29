# Omarchy / Omamobile → BitChord shell

## Remove Omarchy mobile shell (keep BitChord)

This **does not** uninstall Omarchy Mobile or `omamobile-shell` packages. It only stops **Quickshell** and makes **BitChord** the thing `omarchy-launch-shell` starts.

```bash
cd ~/bitchord-shell
git pull
./scripts/remove-omarchy-mobile-shell.sh
```

Then **log out / log in** (or `sudo reboot`).

Same script: `bitchord-remove-omarchy-shell` after `install-on-phone.sh`.

**Do not stop Hyprland.** BitChord is a Wayland client on the same compositor Omarchy Mobile already runs.

Omarchy’s phone UI is **Quickshell**, started by **`omarchy-launch-shell`**, which **restarts** the shell if it exits. You must stop the **supervisor**, not only `quickshell`.

## SSH vs on-device terminal

Over **SSH**, `systemctl --user` often fails with no `$DBUS_SESSION_BUS_ADDRESS` — that is normal. `enable-bitchord-default-shell.sh` still installs the **`~/.local/bin/omarchy-launch-shell` stub** and a **symlink** under `graphical-session.target.wants/` without D-Bus.

After `git pull`, re-run:

```bash
./scripts/enable-bitchord-default-shell.sh
```

Then **log out and in on the phone** (or reboot). To start immediately while the UI is unlocked, on the phone terminal:

```bash
systemctl --user start bitchord-shell-user.service
sudo bitchord-force-start.sh
```

## Switch now (SSH or terminal on the phone)

After [setup-phone.sh](../scripts/setup-phone.sh) / `install-on-phone.sh`:

```bash
cd ~/bitchord-shell
chmod +x scripts/switch-from-omarchy.sh scripts/stop-omarchy-shell.sh
./scripts/switch-from-omarchy.sh
```

Or manually:

```bash
/usr/local/bin/stop-omarchy-shell.sh    # or ./scripts/stop-omarchy-shell.sh
sudo bitchord-force-start.sh
```

Check:

```bash
pgrep -af 'quickshell|bitchord-shell|Hyprland'
bitchord-doctor
journalctl -u bitchord-shell -n 20 --no-pager
```

Session user should match your login (`tablet`):

```bash
grep BITCHORD_SESSION /etc/bitchord/player.env
```

## Omarchy shell came back

`omarchy-launch-shell` is still in your Hyprland autostart (`omarchy-launch-shell` in `default/hypr/autostart.lua`). It will restart Quickshell after login or if something triggers a relaunch.

Find what starts it:

```bash
grep -r omarchy-launch-shell ~/.config/omarchy ~/.config/hypr 2>/dev/null
pgrep -af omarchy-launch-shell
```

### Persistent: BitChord on every login

`switch-from-omarchy.sh` runs **`enable-bitchord-default-shell.sh`**, which:

1. Installs **`~/.local/bin/omarchy-launch-shell`** (stub that execs BitChord — wins over `/usr/bin` when Hyprland autostart uses `PATH`).
2. Enables **`bitchord-shell-user.service`** (stops stray Quickshell and keeps BitChord up).

One-time:

```bash
./scripts/enable-bitchord-default-shell.sh
# or: switch-from-omarchy.sh
```

Then **log out and in** (or reboot).

**Undo:** `rm ~/.local/bin/omarchy-launch-shell` and `systemctl --user disable --now bitchord-shell-user.service`

### Only the Omarchy on-screen keyboard appears

Omarchy Mobile ties the **GNOME accessibility on-screen keyboard** to apps that use **Wayland text-input** (SDL can trigger it). BitChord has no text fields.

After `git pull` and reinstalling the binary:

```bash
./scripts/bitchord-suppress-omarchy-osk.sh   # runs automatically from bitchord-shell-launch.sh
sudo bitchord-force-start.sh
```

Manual check:

```bash
pgrep -af quickshell    # should be empty if Omarchy shell was removed
gsettings get org.gnome.desktop.a11y.applications screen-keyboard-enabled
```

If Quickshell is still running, run `./scripts/remove-omarchy-mobile-shell.sh` again and log out/in.

Rebuild on device so SDL hints + fullscreen fixes apply:

```bash
BITCHORD_BUILD_ON_DEVICE=1 ./scripts/ensure-bitchord-shell-binary.sh
sudo BITCHORD_SHELL_BIN="$HOME/bitchord-shell/bitchord-shell" ./scripts/install-on-phone.sh
```

### Blank or “empty” screen after switching

The shell is **not** a second home screen. In player mode it is a **transparent overlay**; **native `bitchord`** must be running fullscreen underneath (`bitchord-player.service`). If the player is stopped you will only see the status strip over whatever the compositor shows.

Install the native player per [BITCHORD-NATIVE.md](./BITCHORD-NATIVE.md), then:

```bash
sudo systemctl start bitchord-player bitchord-shell
journalctl -u bitchord-player -u bitchord-shell -f
```

Status-bar icons come from a theme `.deb` via `bitchord-extract-deb-icons.sh` → `/usr/share/bitchord-shell/status-icons` (see ARCHITECTURE.md).

Optional Hyprland fullscreen pin: copy [config/hypr/bitchord-shell.conf](../config/hypr/bitchord-shell.conf) into `~/.config/hypr/conf.d/`.

## Go back to Omarchy shell

```bash
sudo bitchord-stop-all.sh
# Log out and log in, or restart Hyprland session, or:
hyprctl dispatch exit   # ends session — you’ll get a fresh login with Omarchy autostart
```

Or from a new login, Omarchy autostart usually brings Quickshell back if BitChord isn’t force-started.