# Third-party licenses

Softfern Calc is built entirely in Rust. The following crates are used
directly. Their full license texts are available in the crates.io packages and
in `Cargo.lock`.

| Crate | License | Purpose |
|---|---|---|
| `softfern-core` 0.1.0 | MIT | Shared metadata, types and About page |
| `softfern-ui` 0.1.0 | MIT | Shared theme and interface components |
| `softfern-icons` 0.1.0 | MIT | Application icons |
| `softfern-config` 0.1.0 | MIT | Typed JSON configuration |
| `iced` 0.14 | MIT | Native graphical interface |
| `iced_winit` 0.14 | MIT | Native window integration |
| `rust_decimal` 1.x | MIT | Precise decimal arithmetic |
| `serde` 1.x | MIT OR Apache-2.0 | Settings/history serialization |
| `serde_json` 1.x | MIT OR Apache-2.0 | JSON storage |
| `dirs` 6.x | MIT OR Apache-2.0 | Platform data directories |
| `chrono` 0.4 | MIT OR Apache-2.0 | History timestamps |
| `auto-launch` 0.6 | MIT | Optional system startup |
| `rfd` 0.15 | MIT | Native save dialog for history export |
| `tracing` 0.1 | MIT | Diagnostics |
| `tracing-subscriber` 0.3 | MIT | Diagnostics |
| `tracing-appender` 0.2 | MIT | Local log file |
| `tempfile` 3.x | MIT OR Apache-2.0 | Tests only |

Transitive dependencies are resolved by Cargo and remain under their own
licenses. They include the Iced rendering, windowing and text stack, `wgpu`,
`winit`, `cosmic-text`, `serde`, and platform integration crates.

## Icons

The application uses the `softfern-icons` 0.1.0 crate. The Softfern icon set is
built on the free Hugeicons Stroke Rounded collection and is redistributed
under the MIT License. No Hugeicons Pro assets are used. Hugeicons is a
trademark of Hugeicons.

The local SVG copies that were bundled with earlier internal builds have been
removed; all icons now come from the published crate.

## Fonts

Softfern Calc uses the default fonts supplied by Iced and the operating
system. No proprietary font files are bundled.

## Application license

Softfern Calc itself is MIT licensed; see `LICENSE`.
