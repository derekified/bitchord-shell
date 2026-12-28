# Orchard Glass — Architecture

Native iOS 27 **Liquid Glass** shell prototype for **OrchardLinux** on **iPhone 6** class hardware (Apple A8, 1 GB RAM, PowerVR GX6450, **750×1334** @2×).

## Goals

- SpringBoard, Lock Screen, Control Center, and Dock — **no real apps** (placeholder tiles + stub launch animation only).
- **&lt; 150–200 MB RSS** at runtime via pre-baked textures, quarter-resolution blur, and a single GLES context.
- **Wayland-first** display path on device; SDL2 abstracts KMS/DRM + compositor vs desktop preview.

## Rendering stack

| Layer | Choice | Rationale |
|-------|--------|-----------|
| Language | **Rust** | Memory safety, small static binary, cross-compile to `aarch64-unknown-linux-gnu`. |
| Window / input | **SDL2** (`wayland`, `x11`) | Same code on Arch ARM (OrchardLinux) and dev machines; maps touch → finger gestures. |
| GPU | **OpenGL ES 3.0** via `glow` | Supported on PowerVR GX6450; no Vulkan/WebGPU requirement on A8/Linux. |
| Text | **fontdue** | Bitmap glyphs uploaded once; time string updated ~1 Hz. |
| Images | **image** (PNG) | Wallpapers + baked icon/glyph atlases. |

### Frame pipeline

1. **Wallpaper** — full-res RGBA8 (procedural gradient or `assets/wallpaper.png`).
2. **Quarter FBO** (`187×334`) — downsample wallpaper once per frame (cheap `GL_LINEAR`).
3. **Separable blur** — horizontal + vertical on quarter buffer (9-tap Gaussian). **No full-screen multi-pass blur on every icon.**
4. **UI composite** — fullscreen quad + rounded-rect instances:
   - Sample blurred backdrop with UV offset (**refraction**).
   - Edge distance → **specular rim** (IconKit `look.json` edge bands scaled to icon size).
   - `u_glass_alpha` blends frost/tint (**transparency slider** / presets).
   - Optional **contrast flip** on sampled backdrop (Liquid Glass UI docs).
5. **Overlays** — Lock / Control Center / app stub use the same glass shader with higher blur mix.

**Icon appearances** (IconKit): uniforms map to Default / Dark / Clear / Tinted — rim strength, veil, and tint from `vendor/IconKit/look.json` (scaled; not running Metal/WebGPU compute).

## Compositor / display backend

### On iPhone 6 (OrchardLinux)

1. **Preferred:** session under **wlroots**-based compositor (e.g. Sway, River) or a minimal orchardshell; `orchard-glass` runs fullscreen `SDL_VIDEO_DRIVER=wayland`.
2. **Fallback:** **KMS/DRM** direct mode — SDL `SDL_VIDEODRIVER=kmsdrm` when no compositor (single-client shell).
3. **Input:** libinput via SDL touch / mouse; gestures implemented in-shell (not compositor).

### Desktop preview (Linux / macOS)

- `SDL_VIDEODRIVER=x11` or `cocoa`; window **750×1334** or scaled (`--scale 2`).
- GLES 3 context via Mesa **Zink** / ANGLE if needed; same binary as ARM with different drivers.

## Memory budget (target)

| Component | Budget |
|-----------|--------|
| Binary + Rust runtime | ~8–15 MB |
| Wallpaper RGBA8 | 750×1334×4 ≈ **4 MB** |
| Quarter color + blur temp | 2 × 187×334×4 ≈ **0.5 MB** |
| Icon/glyph atlas | **&lt; 4 MB** (64² icons, baked) |
| Font atlas | **&lt; 2 MB** |
| SDL + GL driver overhead | **40–80 MB** (varies) |
| **Total target** | **120–180 MB** typical |

No Electron, no embedded browser, no runtime shader compilation every frame (programs linked at start).

## Reference repos — use / adaptation

| Repo | Role in Orchard Glass |
|------|------------------------|
| **[IconKit](https://github.com/jhao941/IconKit)** | Visual spec: `look.json` edge/rim/blur constants; appearance modes. GLES fragment shader approximates layered glass; full WGSL/Metal pipeline is **not** ported — icons are **pre-baked** quarter-res glass tiles at init for GX6450. |
| **[SFSymbols](https://github.com/Rspoon3/SFSymbols)** | Symbol **names** and metadata for status bar, dock, Control Center. Actual glyphs: `scripts/bake-glyphs.py` draws SF-style paths (or export from Apple toolchain where licensed); runtime loads `assets/glyphs.png`. |
| **[Liquid Glass UI docs](https://liquidglass.onemorethink.dev/docs)** | Shader behaviour: rim bend, transparency, springs only while animating. Implemented in `shaders/glass.frag` + `src/spring.rs`. |
| **[iplnchr](https://github.com/wyzuk/iplnchr)** | **UX/gesture map only** (browser simulator): home swipe, CC from top-right, lock/unlock, page dots — adapted in `src/gesture.rs` / `src/shell/*.rs`. No web stack reused. |
| **[OrchardLinux archlinuxarm](https://github.com/OrchardLinux/archlinuxarm)** | Target rootfs: `sdl2`, `mesa` ( GLES ), `wayland`, `libinput`. PKGBUILD / cross notes in `README.md`. |

## Directory layout

```
orchard-glass/
  ARCHITECTURE.md          # this file
  README.md                # build & run
  Cargo.toml
  shaders/                 # GLES 3.0 sources
  assets/                  # wallpaper, atlases (generated optional)
  scripts/                 # vendor fetch, glyph bake, cross-build
  src/
    main.rs                # SDL loop
    app.rs                 # state machine
    layout.rs              # 750×1334 safe areas
    spring.rs              # damped springs
    gesture.rs             # touch → shell actions
    render/                # GL, blur, glass, icons
    shell/                 # status, home, dock, lock, control center, stub
```

## Shell state machine

```mermaid
stateDiagram-v2
  [*] --> Lock
  Lock --> Home: swipe up / unlock
  Home --> AppStub: tap icon
  AppStub --> Home: stub close / home gesture
  Home --> ControlCenter: pull down top-right
  ControlCenter --> Home: dismiss
  Lock --> ControlCenter: pull down (optional shade)
```

## Future (out of scope)

- Real apps, Spotlight, notification payloads.
- IconKit compute stack on Vulkan when A8 drivers allow.
- wlroots shell plugin embedding (current build is standalone client).