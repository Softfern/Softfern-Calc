# Changelog

All notable changes to Softfern Calc are documented here. This project uses
[Semantic Versioning](https://semver.org/).

## 0.1.0 — 2026-12-06

The first public release. This release folds the earlier internal 0.1.0,
0.2.0 and 0.3.0 milestones into one official version and rebuilds the
application on the published Softfern crates.

### Added

- Standard calculator with a safe expression engine: operator precedence,
  parentheses, decimals, negative numbers, percentages and scientific input.
- Scientific calculator with trigonometric and inverse trigonometric
  functions, logarithms, exponents, factorials, constants, degrees/radians and
  scientific notation.
- Programmer calculator with binary, octal, decimal and hexadecimal input,
  bitwise AND/OR/XOR/NOT, bit shifts, 8/16/32/64-bit word sizes, signed
  two's-complement display and readouts in every base.
- Offline unit converter covering length, area, volume, weight, temperature,
  speed, time, energy, pressure, digital storage and angles.
- Searchable calculation history with reuse, copy, delete, clear and JSON
  export. History can be disabled.
- Memory functions: MC, MR, M+, M− and MS with a visible memory indicator.
- Light, dark and system themes with a configurable accent color, typography,
  interface scaling, compact mode and key spacing.
- Accessibility settings for reduced motion, high contrast, larger text and
  visible focus.
- Persistent settings and full keyboard/numpad support.
- Native Windows, Linux and macOS packaging with checksums.

### Changed

- Rebuilt the interface on `softfern-ui` 0.1.0, `softfern-icons` 0.1.0 and
  `softfern-core` 0.1.0, with configuration handled by `softfern-config` 0.1.0.
- Redesigned the header, calculator display, keypad, history panel, settings
  pages, notifications and About page around the shared Softfern design
  system.
- Switched to the shared fern-green palette, typography, spacing, controls,
  focus states and accessibility behavior.
- Kept existing settings and history paths so upgrades preserve local data.
- Reset the public version number to 0.1.0 for the first official release.

### Security and privacy

- No accounts, analytics, advertising, telemetry, update checks or network
  requests.
- Settings, history and logs remain on the local computer.
- Corrupt configuration files are backed up instead of being silently
  overwritten.

### Known limitations

- Graphing is not included in this release.
- There is no cloud sync, automatic updater or plugin system.
- The Windows installer is per-user; no machine-wide MSI is provided.
- macOS app bundles are ad-hoc signed but not notarized.
- Linux packages target x86-64 distributions with a recent glibc and graphics
  stack.

## Planned

- Graphing calculator with native rendering, multiple functions, zoom/pan and
  configurable graph colors.
- Additional accessibility and customization options.
