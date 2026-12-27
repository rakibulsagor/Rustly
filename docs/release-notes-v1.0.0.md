# Rustly v1.0.0

First public release of **Rustly** — a purely Rust calculator and converter for Android.

## Download

- **APK:** `rustly-1.0.0.apk` (attach to this release)
- **Package:** `com.rustly.app` · **Version name:** `1.0.0` · **Version code:** `16842752`
- **Requirements:** Android 7.0+ (API 24), portrait
- **ABIs:** `arm64-v8a`, `armeabi-v7a`
- **Size:** 19,670,854 bytes (~18.8 MiB)
- **SHA-256:** `63225f3094bb7bcfd567a807c12c52a120a129ab55c68881337a5532d35fe587`

## What's inside

**Calculator**
- Live expression and result preview with correct precedence
- Scientific drawer: DEG/RAD, 2nd functions, trig, logs, roots, powers, `π`, `e`, factorial, percent
- History grouped by Today / Yesterday with clear
- Long-press a key to copy; haptic feedback

**Converters (24 tools)**
- Currency (offline, editable rates, BDT default), Length, Mass, Area, Volume, Time, Data, Speed, Temperature
- Discount, EMI, Bill split, Zakat (cash / gold / silver / business goods / debts + editable nisab)
- BMI, Land (decimal / katha / bigha / sq ft, editable), GPA (4.0 scale, saved semesters + CGPA)
- Cash counter, Amount in words (Lakh/Crore & International), Step solver, Password entropy
- Numeral system, Programmer, Subnet, Hash / Base64
- Long-press tiles on the Converter grid to pin Favorites; star button on every tool header

**Settings**
- Dark and light themes following the Stitch design system
- Accent presets plus custom RGB picker
- Haptics toggle, Lakh/Crore vs International grouping, version card

## Under the hood

- 100% Rust app logic and UI: `eframe`/`egui` (glow) on `android-activity` NativeActivity
- No Kotlin/Java code, no webview, no YAML; JNI used only for haptics and clipboard
- Bundled fonts: Red Hat Text, Radio Canada Big, Spline Sans Mono, Material Symbols Outlined
- Settings, history, favorites and editable rates persist as JSON in app-private storage
- 40 unit tests pass on the host (`cargo test --lib`), including headless rendering of all
  29 screens in both themes and painted-text checks on the key screens

## Install

1. Download `rustly-1.0.0.apk` below.
2. Allow installation from unknown sources when prompted (or `adb install -r rustly-1.0.0.apk`).
3. Open **Rustly**.

## Notes and limitations

- **Not run on a physical device or emulator** in the build environment; the APK was
  verified structurally (signed, aligned, manifest/ABIs checked with `aapt` and
  `apksigner`) and its UI logic verified via host tests.
- Currency rates are **offline indicative defaults** and editable in the tool; nothing
  fetches live rates.
- The APK bundles variable fonts, so it is somewhat larger than a typical calculator app.
- Password entropy is an estimate and is never saved or logged.

## License

MIT
