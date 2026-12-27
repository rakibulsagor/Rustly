# Rustly

A purely Rust calculator and converter for Android (and desktop), built with
[`eframe`](https://github.com/emilk/egui/tree/master/crates/eframe) /
[`egui`](https://github.com/emilk/egui) on
[`android-activity`](https://github.com/rust-mobile/android-activity) — no Kotlin, no Java,
no YAML, no webview. JNI is used only for haptics and clipboard access.

The visual design follows the Stitch references in [`design/`](design/).

## Features

**Calculator**
- Live expression + preview result as you type, with proper operator precedence
- Scientific mode (DEG/RAD toggle, `2nd` functions, trig, `ln`/`log`, `√`, `xʸ`, `1/x`, `π`, `e`, `!`, `%`)
- History screen grouped by Today / Yesterday, with clear
- Long-press keys to copy, haptic feedback on key presses

**Converter (`24` tools)**
- **Units:** Currency (offline with editable BDT-based rates, BDT default), Length, Mass,
  Area, Volume, Time, Data, Speed, Temperature
- **Finance:** Discount, EMI, Bill split, Zakat (cash, gold, silver, business goods,
  debts, editable nisab threshold)
- **Everyday:** BMI, Land (decimal / katha / bigha / sq ft, editable), GPA (BD 4.0 scale,
  saved semesters with CGPA), Cash counter (1000 down to 1 notes with steppers and
  subtotals), Amount in words (Lakh/Crore and International), Step solver (step-by-step
  evaluation), Password entropy
- **Developer:** Numeral system, Programmer (bases + bitwise), Subnet calculator,
  Hash / Base64 (MD5, SHA-256, Base64, hex)
- Long-press any tile to add it to **Favorites**; star button on every tool header

**Settings**
- Dark / light theme following the Stitch palette
- Accent presets plus custom RGB picker
- Haptics toggle
- Lakh/Crore vs International number grouping
- Version card

All data stays on-device: settings, history, favorites, currency rates, land units,
GPA semesters, and password guesses are saved as JSON under the app's private data
directory. Password input is never saved or logged.

## Project layout

```
src/
  lib.rs         library exports + Android `android_main` entry point
  main.rs        desktop entry point (eframe)
  convert.rs     evaluator, step solver, and all conversion/tool math + tests
  theme.rs       design tokens, fonts, Material Symbols icons, egui styling
  storage.rs     persisted AppState (JSON, atomic write)
  platform.rs    data dir, haptics and clipboard (JNI on Android, no-ops/shim on desktop)
  ui/
    mod.rs       app state, navigation, shared widgets, headless render tests
    calculator.rs
    converter.rs
    settings.rs
    units.rs     unit converters and smaller tools
    tools.rs     cash counter, amount in words, zakat, step solver, password
assets/fonts/    bundled Red Hat Text, Radio Canada Big, Spline Sans Mono, Material Symbols
android/res/     launcher icons (legacy + adaptive)
design/          Stitch design references (HTML + screenshots)
```

## Build and test

Requires a recent stable Rust toolchain.

```bash
cargo test --lib        # 40 unit tests: math, evaluator, storage, UI logic, headless render + content
cargo run               # desktop build (380×820 window)
```

### Android APK

Requirements: Android SDK (platform 35, build-tools), NDK 28, JDK 17, and `cargo-apk`:

```bash
cargo install cargo-apk
rustup target add aarch64-linux-android armv7-linux-androideabi
```

```bash
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
export JAVA_HOME=/path/to/jdk-17
export PATH="$JAVA_HOME/bin:$HOME/.local/bin:$PATH"

# Debug APK (auto-signed with the debug keystore)
cargo apk build --lib

# Release APK (signed with a release keystore)
export CARGO_APK_RELEASE_KEYSTORE="$PWD/android/keystore/rustly-release.keystore"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="<keystore password>"
cargo apk build --lib --release
```

Outputs: `target/debug/apk/rustly.apk` and `target/release/apk/rustly.apk`.

> Note: `android/keystore/` is ignored by git; generate your own keystore with `keytool`
> if you rebuild signed releases.

APK metadata:

| Field | Value |
| --- | --- |
| Package | `com.rustly.app` |
| Version name | `1.0.0` |
| Min SDK / Target SDK | 24 (Android 7.0) / 35 |
| Native ABIs | `arm64-v8a`, `armeabi-v7a` |
| Activity | `android.app.NativeActivity` (portrait) |

## Verification notes

- `cargo test --lib` passes: 40 tests covering evaluator precedence/errors, number
  formatting (Lakh/Crore + International), all converters, step solver, amount in
  words, zakat, land units, EMI, discount, bill split, BMI, programmer/subnet/hash
  helpers, password entropy, storage round-trip, and headless egui rendering of all
  29 screens in both themes and at a narrow 320×560 viewport, plus painted-text
  assertions on the key screens (which caught and fixed a real egui layout bug on the
  Zakat screen where a bare right-to-left layout hid everything below the result card).
- Release APK is verified with `aapt dump badging` (package/version/ABIs) and
  `apksigner verify`.
- **Not verified on a device or emulator:** no Android device/emulator was available in
  the build environment, so on-device runtime behavior (touch, haptics, JNI clipboard)
  has not been exercised live. The desktop binary was compiled but not launched
  visually for the same reason (no display available).

## Download

See the [Releases page](https://github.com/rakibulsagor/Rustly/releases) for the signed
APK and release notes.

## License

MIT
