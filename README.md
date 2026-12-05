<div align="center">
  <img src="https://github.com/Softfern.png?size=200" width="100" alt="Softfern" />

  # Softfern Calc

  **Simple software for everyone.**

  A free, open-source, native desktop calculator built with Rust and Iced.

  ![Version](https://www.shieldcn.dev/badge/version-0.3.0-green.svg?logo=false)
  ![License](https://www.shieldcn.dev/badge/license-MIT-blue.svg?logo=false)
  ![Platform](https://www.shieldcn.dev/badge/platform-desktop-slate.svg?logo=false)
</div>

Softfern Calc is a lightweight replacement for the everyday system calculator.
It starts instantly, stays offline, and keeps your calculations and settings on
your computer. No accounts, no telemetry, no ads, no subscriptions.

## Screenshot

![Softfern Calc standard calculator](docs/screenshot.png)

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
  font size, scaling, compact mode and button spacing.
- **Keyboard support** — full numeric keypad, shortcuts for modes, history,
  settings, copy/paste and quit.
- **Native and private** — real window decorations, no WebView, no network
  access and no background services.

## Installation

Download a package from the
[latest release](https://github.com/Softfern/Softfern-Calc/releases/latest).

- **Windows** — extract `softfern-calc-windows-x86_64.zip` and run
  `softfern-calc.exe`. The build is portable; no installer is required.
- **Linux** — extract `softfern-calc-linux-x86_64.tar.gz` and run the
  `softfern-calc` binary.
- **macOS** — extract `softfern-calc-macos-x86_64.tar.gz` and run the binary.

Every release includes SHA-256 checksum files.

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
| Windows 10 / 11 | Supported (portable x86-64 build) |
| Linux | Supported (x86-64 binary) |
| macOS | Best effort (built in CI) |

## Roadmap

Graphing is planned for version 0.4.0 and is not included in this release. See
[CHANGELOG.md](CHANGELOG.md) for the implemented milestones.

## License

MIT — see [LICENSE](LICENSE). Third-party and icon licenses are listed in
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) and
[assets/icons/hugeicons/LICENSE.md](assets/icons/hugeicons/LICENSE.md).

Icons are Hugeicons Stroke Rounded (free), used under the MIT License.
Hugeicons is a trademark of Hugeicons.
