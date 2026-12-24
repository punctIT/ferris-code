# The installer

`crates/installer` makes the two files that go on a release:

```sh
cargo make installer
```

`cargo run -p installer` does the same without cargo-make. The first time it takes as long as a release build of the app. At the end
there are two files in `target/installer`, and their size and SHA-256 on the screen:

| File                          | What it is                                                                      |
| ----------------------------- | ------------------------------------------------------------------------------- |
| `ferris-code-<version>-x64.msi`   | The package of Windows Installer, with the app, its license and its icon    |
| `ferris-code-<version>-setup.exe` | A window that installs, updates and uninstalls, with the same MSI inside    |

Nothing has to be downloaded for it: the package is written with `msi.dll` and packed with `makecab.exe`, which every Windows has.

## Make a release

1. Raise `version` in the `Cargo.toml` of the project. Windows replaces an older version with a newer one, never the other way
   around.
2. Run `cargo make installer`.
3. Try the setup program on a computer where the app was never built: install it, start it, uninstall it.
4. On GitHub, draft a release with a tag such as `v0.1.0`, attach both files and paste their SHA-256.

**With a certificate**, sign the app first and hand it over with `cargo run -p installer -- --app <the signed app>`, then sign the
MSI and the setup program. Without one, Windows warns those who open them.

## What is where

| Path                      | What it does                                                                                    |
| ------------------------- | ----------------------------------------------------------------------------------------------- |
| `src/main.rs`             | The tool: builds the app and the setup program, makes the package, puts them together           |
| `src/product/`            | The name, the version, the maker, and the code that ties all versions together; `payload.rs` puts the MSI into the setup program, and takes it out again |
| `src/package/`            | The MSI: `tables.rs` says what is in it, `database.rs` writes it, `cabinet.rs` packs the files, `codes.rs` makes the codes |
| `src/setup/steps/`        | What the setup program does: `flow.rs` goes from page to page, `pages.rs` has their texts        |
| `src/setup/system/`       | `installer_engine.rs` asks Windows Installer, `installed.rs` and `running_app.rs` look at what is there, `unpacked.rs` holds the unpacked MSI |
| `src/setup/window/`       | The window: `frame.rs` is the window itself, `scene.rs` what is in it, `ferris.rs` moves Ferris, `canvas.rs` draws with Direct2D |
| `src/bin/ferris-code-setup/` | The setup program                                                                            |
| `windows/`                | Its icon, manifest and pictures                                                                 |

## The package

- It installs for one person, in `%LOCALAPPDATA%\Programs\ferris-code`, with a shortcut in the Start menu. It asks for no
  administrator and changes nothing for others on the computer.
- `upgrade_code` in `product/mod.rs` must stay the same forever: with it Windows finds the version that is already there. The code of
  the product is new in every package, so each one replaces the one before, even with the same version.
- What the app saves is never in the package, so nothing deletes it.
- The app is built with the C library inside (`+crt-static`). Without that it wouldn't start on a computer that never had Visual C++.

## The setup program

It opens on the page that fits: install, update, install again, or only uninstall when a newer version is there. If the app is open, it asks before
it closes it. What Windows Installer did the last time is in `%TEMP%\ferris-code-setup.log`.

The window looks like the start page of the app, but shares no code with it: the setup program has to be small and start on any computer.
The pictures in `windows/art` are taken from the app: `beach.jpg` is its beach, and `ferris.jpg` has the frames of four of its acts,
with their outline in `ferris-shape.png`. `ferris.rs` says where each act is on that sheet. When Windows is told not to show animations, nothing moves.

For scripts there are two switches:

| Command                                | What it does                      |
| -------------------------------------- | --------------------------------- |
| `ferris-code-…-setup.exe /quiet`       | Installs or updates, without a window |
| `ferris-code-…-setup.exe /uninstall /quiet` | Uninstalls, without a window |

They end with 0 when it worked, 170 when the app is open, and another number when it didn't work. The MSI takes the usual switches of `msiexec`.

---

[All pages](../README.md)
