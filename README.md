# ferris-code

A coding agent for the desktop, written in Rust, with a small 3D crab for company. The app itself is
called **rust-code**.

> **Early days.** The desktop app works, but it still talks to a built-in mock backend: sessions,
> models and replies are sample data. The real service and the terminal app are only placeholders.

## Run it

You need Rust 1.95 or newer.

```sh
cargo run -p rust-code-gui
```

It is developed on Windows. Linux and macOS have not been tested yet.

The fonts from the design are optional; [assets/fonts](assets/fonts/README.md) lists them. Without
them the app uses the fonts of your system.

## What is where

| Path                                         | What it is                                            |
| -------------------------------------------- | ----------------------------------------------------- |
| [crates/common](crates/common)               | Types shared by every crate, and the protocol         |
| [crates/rust-code-gui](crates/rust-code-gui) | The desktop app                                       |
| [crates/service](crates/service)             | The agent service (placeholder)                       |
| [crates/rust-code-cui](crates/rust-code-cui) | The terminal app (placeholder)                        |
| [assets](assets)                             | Mascot images and the folder for fonts                |

[ARCHITECTURE.md](ARCHITECTURE.md) explains how the desktop app is put together and where to make a
change.

## Before you send a change

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

With [cargo-make](https://github.com/sagiegurari/cargo-make) installed, `cargo make ci` checks the
formatting and runs clippy, the build and the tests.

## License

MIT
