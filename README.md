# ferris-code

A coding agent for the desktop, written in Rust, with a small 3D crab for company. The app itself is
called **rust-code**.

> **Early days.** The desktop app and the service talk to each other, but the service only has sample
> data: sessions, models and replies are made up. The terminal app is a placeholder.

## Run it

You need Rust 1.95 or newer.

The app gets everything it shows from the service, so start both, each in its own terminal:

```sh
cargo run -p service
cargo run -p rust-code-gui
```

The order doesn't matter: the app connects by itself once the service runs, and says “Service unavailable,
retrying…” until then. They talk over a named pipe, `rust-code-service` (a local socket on Linux and
macOS). Set `RUST_CODE_PIPE` for both to use another name.

Your theme, preferences, recent folders and panel widths are kept in `settings.toml`: in
`%APPDATA%\rust-code` on Windows, `~/.config/rust-code` on Linux and
`~/Library/Application Support/rust-code` on macOS.

It is developed on Windows. Linux and macOS have not been tested yet.

The fonts from the design are optional; [assets/fonts](assets/fonts/README.md) lists them. Without
them the app uses the fonts of your system.

## What is where

| Path                                         | What it is                                            |
| -------------------------------------------- | ----------------------------------------------------- |
| [crates/common](crates/common)               | Types shared by every crate, and the protocol         |
| [crates/rust-code-gui](crates/rust-code-gui) | The desktop app                                       |
| [crates/service](crates/service)             | The service: sessions, models, folders (sample data)  |
| [crates/rust-code-cui](crates/rust-code-cui) | The terminal app (placeholder)                        |
| [assets](assets)                             | Mascot images and the folder for fonts                |

[ARCHITECTURE.md](ARCHITECTURE.md) explains how the app and the service are put together and where to make a
change.

## Before you send a change

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

With [cargo-make](https://github.com/sagiegurari/cargo-make) installed, `cargo make ci` checks the
formatting and runs clippy, the build and the tests, and `cargo make run-all` starts both programs.

## License

MIT
