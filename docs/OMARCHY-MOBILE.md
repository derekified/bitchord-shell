# Omarchy / Omamobile → BitChord shell

**Do not stop Hyprland.** BitChord is a Wayland client on the same compositor Omarchy Mobile already runs.

Omarchy’s phone UI is **Quickshell**, started by **`omarchy-launch-shell`**, which **restarts** the shell if it exits. You must stop the **supervisor**, not only `quickshell`.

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

For a **persistent** handoff you need either to stop calling `omarchy-launch-shell` at session start (Omarchy-specific override — only if you know you won’t need the Omarchy UI on that boot), or run `switch-from-omarchy.sh` after each graphical login (e.g. from a user systemd oneshot). We don’t patch Omarchy packages from this repo; treat that as advanced.

## Go back to Omarchy shell

```bash
sudo bitchord-stop-all.sh
# Log out and log in, or restart Hyprland session, or:
hyprctl dispatch exit   # ends session — you’ll get a fresh login with Omarchy autostart
```

Or from a new login, Omarchy autostart usually brings Quickshell back if BitChord isn’t force-started.