<div align="center">
  <img src="https://github.com/Softfern.png?size=200" width="100" alt="Softfern" />

  # Softfern Calc

  **Simple software for everyone.**

  A free, open-source, native desktop calculator built with Rust and Iced.

  ![Version](https://www.shieldcn.dev/badge/version-0.1.0-green.svg?logo=false)
  ![License](https://www.shieldcn.dev/badge/license-MIT-blue.svg?logo=false)
  ![Platform](https://www.shieldcn.dev/badge/platform-desktop-slate.svg?logo=false)
  ![Rust](https://www.shieldcn.dev/badge/rust-1.88-orange.svg?logo=false)
</div>

Softfern Calc is a lightweight replacement for the everyday system calculator.
It starts instantly, stays offline, and keeps your calculations and settings on
your computer. No accounts, no telemetry, no ads, no subscriptions.

The interface is built with the published **Softfern Core**, **Softfern UI**,
**Softfern Icons** and **Softfern Config** crates. It is a real native
application: Rust and Iced all the way down, with no Electron, Tauri, WebView,
JavaScript, HTML or CSS.

## Screenshots

![Softfern Calc standard calculator](docs/screenshot.png)

![Softfern Calc appearance settings](docs/settings.png)

## Features

- **Standard** — arithmetic, percentages, square roots, squares, reciprocals,
  parentheses, signs and five memory functions.
- **Scientific** — trigonometric and inverse trigonometric functions,
  logarithms, exponents, factorials, constants, degrees/radians and scientific
  notation.
- **Programmer** — binary, octal, decimal and hexadecimal input, bitwise
  AND/OR/XOR/NOT, shifts, 8/16/32/64-bit word sizes and signed display.
- **Unit converter** — offline conversions for length, area, volume, weight,
  temperature, speed, time, energy, pressure, digital storage and angles.
- **History** — searchable, reusable, deletable and exportable; can be disabled.
- **Themes** — light, dark and system, with a configurable fern-green accent,
  typography, interface scaling, compact mode and key spacing.
- **Accessibility** — reduced motion, high contrast, larger text, visible focus
  and full keyboard operation.
- **Native and private** — real window decorations, no WebView, no network
  access and no background services.

## Installation

Download the package for your platform from the
[latest release](https://github.com/Softfern/Softfern-Calc/releases/latest).
Every asset has a matching `.sha256` file, and the release also includes a
combined `SHA256SUMS.txt`.

### Windows (x86-64)

- `softfern-calc-windows-x86_64-setup.exe` — per-user installer with Start menu
  and optional desktop shortcuts. Administrator access is not required.
- `softfern-calc-windows-x86_64.zip` — portable build. Extract it and run
  `softfern-calc.exe`.
- `softfern-calc-windows-x86_64.exe` — the standalone executable, for users who
  prefer to manage their own folder.

### Linux (x86-64)

- `softfern-calc-linux-x86_64.AppImage` — make it executable and run it. The
  AppImage bundles the application and its non-system libraries.
- `softfern-calc-linux-x86_64.tar.gz` — extract it and run the `softfern-calc`
  binary. Your distribution must provide the usual X11/Wayland and graphics
  libraries.

### macOS (Apple Silicon and Intel)

- `softfern-calc-macos-aarch64.zip` — Apple Silicon (M-series) app bundle.
- `softfern-calc-macos-x86_64.zip` — Intel app bundle.

Extract the ZIP, drag **Softfern Calc.app** to Applications, and open it. The
macOS builds are ad-hoc signed but not notarized. If Gatekeeper blocks the
first launch, right-click the app and choose **Open**, or remove the quarantine
attribute:

```bash
xattr -dr com.apple.quarantine "/Applications/Softfern Calc.app"
```

## Building from source

Requirements: Rust 1.88 or newer and Cargo.

```bash
git clone https://github.com/Softfern/Softfern-Calc.git
cd Softfern-Calc
cargo build --release
```

The executable is written to `target/release/softfern-calc` (with `.exe` on
Windows). Run the checks used by CI with:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

On Debian or Ubuntu, install the native build dependencies first:

```bash
sudo apt-get install libxkbcommon-dev libwayland-dev libx11-xcb-dev \
  libxkbcommon-x11-dev libxcb-randr0-dev libxcb-xfixes0-dev \
  libxcb-shape0-dev libxcb-xkb-dev libxcb-icccm4-dev \
  libxcb-keysyms1-dev libxcb-render-util0-dev libxcb-util-dev
```

## Architecture

- `softfern-core` supplies application metadata, the shared About page and
  common types.
- `softfern-ui` supplies the theme, typography, spacing, controls, settings
  layout, toolbar, notifications, sidebar and accessibility behavior.
- `softfern-icons` supplies every icon in the application.
- `softfern-config` supplies typed, version-tolerant JSON configuration.
- `softfern-calc` supplies the calculator engine, history, platform integration
  and application-specific keypad layouts.

Settings and history remain in the existing local data directory
(`%APPDATA%\softfern-calc` on Windows, the platform data directory elsewhere),
so upgrading does not discard existing data.

## Precision

Basic arithmetic uses `rust_decimal` with 28-digit decimal precision.
Scientific functions use `f64` internally and are accurate to roughly 15
significant decimal digits. Programmer arithmetic is fixed-width and wraps at
the selected word size. Results are rounded to the decimal precision configured
in Settings.

## Privacy

All calculations, history and settings are stored locally. Softfern Calc does
not contain analytics, advertising, tracking, accounts or update checks.

## Supported platforms

| Platform | Status |
|---|---|
| Windows 10 / 11 (x86-64) | Supported: installer, portable ZIP and standalone executable |
| Linux (x86-64) | Supported: AppImage and TAR.GZ; X11 and Wayland through winit |
| macOS 11+ (Apple Silicon) | Supported: app bundle |
| macOS 11+ (Intel) | Supported: app bundle |

Release packages are built by the
[release workflow](.github/workflows/release.yml) after the same code passes
formatting, Clippy, tests and a release build in
[CI](.github/workflows/ci.yml) on Windows, Linux and macOS. The macOS x86-64
package is cross-compiled on Apple Silicon and is not executed by CI. Packages
are only published after every platform job succeeds.

## Limitations

- Graphing is planned for a later release and is not included in 0.1.0.
- There is no cloud sync, account system, automatic updater or plugin system.
- The Windows installer is per-user; there is no machine-wide MSI package.
- The macOS app bundles are not notarized by Apple.
- Linux packages are built for x86-64 and target distributions with a
  reasonably recent glibc and graphics stack.

## Roadmap

Graphing, additional accessibility options and further customisation are
planned. See [CHANGELOG.md](CHANGELOG.md) for the implemented milestones.

## License

MIT — see [LICENSE](LICENSE). Third-party and icon licenses are listed in
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Icons are provided by the Softfern Icons crate, built on Hugeicons Stroke
Rounded (free), used under the MIT License. Hugeicons is a trademark of
Hugeicons.
