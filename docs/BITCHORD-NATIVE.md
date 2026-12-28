# Native Linux BitChord (not Android)

The appliance runs **BitChord as a native Linux program** on OrchardLinux: the same **Compose / JVM UI** from [TeamBitChord/BitChord](https://github.com/TeamBitChord/BitChord) (`sharedUi`), fullscreen on Wayland. It is **not** the Android APK, **not** Waydroid, and **not** the separate [BitChord-PC](https://github.com/TeamBitChord/BitChord-PC) Electron app.

## What the shell expects

| Item | Value |
|------|--------|
| Executable | `bitchord` on `PATH`, or `BITCHORD_NATIVE_BIN` |
| Library root | `/var/lib/bitchord/Music/Library` (`BITCHORD_LIBRARY_PATH`) |
| Data dir | `/var/lib/bitchord/.local/share/bitchord` (`BITCHORD_DATA_DIR`) |
| Display | Wayland compositor; player runs fullscreen under the shell chrome |

`bitchord-shell` does not modify BitChord’s UI. It only draws the status bar and settings layer and bridges NetworkManager / BlueZ / Samba sync.

## Building BitChord for Linux ARM (off the phone)

Build on an x86_64 or aarch64 machine with JDK 17+ and Gradle; **do not** use the Android SDK for the Linux-only graph.

```bash
git clone https://github.com/TeamBitChord/BitChord.git
cd BitChord
# Ensure no Android SDK is active (settings.gradle.kts then includes JVM/desktop targets only).
unset ANDROID_HOME ANDROID_SDK_ROOT
rm -f local.properties

./gradlew tasks --all | rg -i 'linux|desktop|jvm|package'
```

Run the **Linux distribution / package** task your tree exposes (names vary by branch), for example:

```bash
./gradlew :linuxApp:packageReleaseDistributionForCurrentOs
# or
./gradlew :desktop:packageReleaseUberJarForCurrentOS
```

Copy the resulting **`bitchord`** launcher and its `lib/` bundle to the phone, e.g.:

```bash
rsync -av build/.../bitchord/ phone:/usr/lib/bitchord/
ssh phone 'sudo ln -sf /usr/lib/bitchord/bin/bitchord /usr/bin/bitchord'
```

Use an **aarch64** build on the phone (`file /usr/bin/bitchord` must show `ARM aarch64`).

If your BitChord checkout only lists `:shared` and `:sharedUi` without a Linux app module yet, use a branch or package that ships the Linux entry point, or install an OrchardLinux `bitchord` package when published—the shell integration stays the same.

## Verify before enabling systemd

```bash
export BITCHORD_LIBRARY_PATH=/var/lib/bitchord/Music/Library
bitchord --fullscreen --kiosk
```

Then install shell units (`install-on-phone.sh`) so `bitchord-player.service` starts this launcher.