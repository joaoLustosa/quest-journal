# Quest Journal

A lightweight, local-first progress tracking application inspired by
the mission and story progression systems of modern open-world games.

## Status

Early development.

Initial platform: Linux Desktop.

Future platform: Android.

## Architecture

The application is built around a shared Rust application core.

Planned components:

- `quest-core`: Domain models, dependencies and progression rules.
- `quest-storage`: SQLite persistence and database migrations.
- `desktop`: Slint desktop interface and desktop integration.

Application logic will remain independent of the user interface
and persistence implementation.

## Technology

- Rust
- Slint
- SQLite
- Clap
- Local IPC

## Requirements

- Rust 1.100.1
- Cargo
- Linux X11 development libraries

## Development

Run the desktop application:

    cargo run -p quest-journal-desktop

Check formatting:

    cargo fmt --all -- --check

Run Clippy:

    cargo clippy --workspace --all-targets -- -D warnings

Run tests:

    cargo test --workspace

## Licensing

Quest Journal source code is distributed under the MIT License.

Third-party dependencies retain their respective licenses.
See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Slint is used under the Slint Royalty-Free Desktop, Mobile,
and Web Applications License 2.0.
