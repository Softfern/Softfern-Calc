# Third-party licenses

Softfern Calc is built entirely in Rust. The following crates are used
directly. Their full license texts are available in the crates.io packages and
in `Cargo.lock`.

| Crate | License | Purpose |
|---|---|---|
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
licenses.

## Icons

All bundled SVGs in `assets/icons/hugeicons/` come from the free Hugeicons
Stroke Rounded collection and are redistributed under the MIT License. The
license notice is included in `assets/icons/hugeicons/LICENSE.md`. Hugeicons is
a trademark of Hugeicons. No Hugeicons Pro assets are used.

## Application license

Softfern Calc itself is MIT licensed; see `LICENSE`.
