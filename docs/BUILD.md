# Build & verify (aarch64 + display)

## Reproducible native build

```bash
cargo build --release --locked
cargo test --locked 2>/dev/null || true
./target/release/bitchord-shell --version
BITCHORD_SHELL_PREVIEW=1 ./target/release/bitchord-shell --self-test
./target/release/bitchord-shell --screenshot=/tmp/bitchord-shell.png
```

On a phone, the shell regenerates the wallpaper and blur chain at **native drawable resolution** (up to 2160px wide) so GLES is not upscaling a 750×1334 texture. Touch/mouse coords use drawable size, not `--scale`.

## Cross-build (same as CI)

```bash
sudo dpkg --add-architecture arm64
sudo apt-get update
sudo apt-get install -y gcc-aarch64-linux-gnu pkg-config libsdl2-dev:arm64 libgles2-mesa-dev:arm64
rustup target add aarch64-unknown-linux-gnu
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export PKG_CONFIG_ALLOW_CROSS=1
export PKG_CONFIG_PATH=/usr/lib/aarch64-linux-gnu/pkgconfig
cargo build --release --target aarch64-unknown-linux-gnu --locked
./scripts/package-aarch64-dist.sh target/aarch64-unknown-linux-gnu/release/bitchord-shell
```

Tarball **must** list `shaders/` (GLES sources are not embedded in the binary).

## On-device display check

```bash
export SDL_VIDEODRIVER=wayland
export XDG_RUNTIME_DIR=/run/user/$(id -u)
export WAYLAND_DISPLAY=wayland-1   # hyprctl → actual name
export BITCHORD_SHADER_DIR=$HOME/bitchord-shell/shaders

bitchord-shell --self-test
bitchord-shell 2>&1 | tee /tmp/bitchord-shell.log
```

Expected stderr lines:

```
[bitchord-shell] bitchord-shell 0.2.0
[bitchord-shell] shaders: /usr/share/bitchord-shell/shaders
[bitchord-shell] window logical=… drawable=…
```

If drawable is much larger than 750×1334, recent builds map the full framebuffer (not a blank margin).

## systemd

```bash
journalctl -u bitchord-shell -f
sudo bitchord-force-start.sh
```

## Common failures

| Symptom | Cause | Fix |
|--------|--------|-----|
| Instant exit code 1 | Missing shaders path | Install `shaders/` to `/usr/share/bitchord-shell/shaders` or set `BITCHORD_SHADER_DIR` |
| Black / empty screen | Viewport was 750×1334 on full-HD phone | Update binary; check drawable= log line |
| OSK only (Omarchy) | Quickshell / a11y keyboard | `./scripts/remove-omarchy-mobile-shell.sh` |
| No Wayland | SSH only | Unlock phone UI; check `WAYLAND_DISPLAY` |