# Build & verify (aarch64 + display)

## Reproducible native build

```bash
cargo build --release --locked
cargo test --locked 2>/dev/null || true
./target/release/bitchord-shell --version
BITCHORD_SHELL_PREVIEW=1 ./target/release/bitchord-shell --self-test
./target/release/bitchord-shell --screenshot=/tmp/bitchord-shell.png
```

The shell lays out in iOS points and renders at the native drawable resolution.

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

Shaders and design tokens are embedded in the binary.

## On-device display check

```bash
export SDL_VIDEODRIVER=wayland
export XDG_RUNTIME_DIR=/run/user/$(id -u)
export WAYLAND_DISPLAY=wayland-1   # hyprctl → actual name

bitchord-shell --self-test
bitchord-shell 2>&1 | tee /tmp/bitchord-shell.log
```

Expected stderr lines:

```
[bitchord-shell] bitchord-shell 0.3.0
[bitchord-shell] framebuffer …
[bitchord-shell] font: /usr/share/bitchord-shell/fonts/sf_pro_display_regular.otf
```

## systemd

```bash
journalctl -u bitchord-shell -f
sudo bitchord-force-start.sh
```

## Common failures

| Symptom | Cause | Fix |
|--------|--------|-----|
| Plain font or fallback icons | SF Pro missing | `sudo bitchord-fetch-fonts.sh /usr/share/bitchord-shell/fonts` |
| Black / empty screen | Outdated binary | `./scripts/setup-phone.sh --pull` |
| OSK only (Omarchy) | Quickshell / a11y keyboard | `./scripts/remove-omarchy-mobile-shell.sh` |
| No Wayland | SSH only | Unlock phone UI; check `WAYLAND_DISPLAY` |