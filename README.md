# Orchard Glass

Lightweight **iOS 27 Liquid Glass** shell prototype (SpringBoard, Lock Screen, Control Center, Dock) for **Arch Linux ARM** / [OrchardLinux](https://github.com/OrchardLinux/archlinuxarm) on iPhone 6–class hardware (**750×1334**, Apple A8, 1 GB RAM).

No real apps — placeholder tiles and a stub open/close animation only.

## Architecture

See [ARCHITECTURE.md](./ARCHITECTURE.md) for rendering stack, memory budget, compositor options, and how reference projects are adapted.

## Quick start (desktop preview)

**Dependencies (Arch / ALARM):**

```bash
sudo pacman -S --needed sdl2 mesa libglvnd wayland
```

**Dependencies (Debian/Ubuntu dev VM):**

```bash
sudo apt install libsdl2-dev libegl1-mesa-dev libgles2-mesa-dev
```

**Build & run:**

```bash
cargo build --release
./target/release/orchard-glass --scale=1.5
```

| Input | Action |
|--------|--------|
| Swipe up (bottom) | Unlock / home / close stub |
| Swipe down (top-right) | Control Center |
| Swipe left/right | Home pages / dismiss CC |
| Click icon | Stub launch animation |
| Drag CC slider | Liquid Glass transparency |
| `L` | Lock |
| `→` / `←` | Open / close Control Center |
| `Esc` | Quit |

## Cross-compile for `aarch64` (Arch Linux ARM)

On an x86_64 Arch host with cross toolchain:

```bash
rustup target add aarch64-unknown-linux-gnu
./scripts/cross-build-aarch64.sh
```

Copy `target/aarch64-unknown-linux-gnu/release/orchard-glass` to the device.

On the phone (OrchardLinux):

```bash
export SDL_VIDEODRIVER=wayland   # or kmsdrm
export SDL_VIDEO_FULLSCREEN=1
./orchard-glass
```

## Reference vendors

Optional clones for shaders/constants (not required to build):

```bash
./scripts/fetch-vendors.sh
```

- **IconKit** — `look.json` rim/blur constants; icon appearance modes  
- **SFSymbols** — symbol naming; status/dock glyphs (runtime atlas is procedural; replace via `scripts/bake-glyphs.py`)  
- **iplnchr** — gesture / navigation reference  
- **Liquid Glass UI** — visual behaviour ([docs](https://liquidglass.onemorethink.dev/docs))  

## Project layout

```
Cargo.toml
ARCHITECTURE.md
shaders/          # GLES 3.0
src/
  main.rs         # SDL loop
  app.rs          # shell state
  render/         # GL renderer + quarter-res blur
  shell/          # lock, home, dock, control center
scripts/
```

## License

MIT — demo assets and vendor repos retain their own licenses.