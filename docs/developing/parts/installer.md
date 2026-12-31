# The installer

`crates/installer` makes the files that go on a release, for the system it runs on:

```sh
cargo make installer
```

`cargo run -p installer` does the same without cargo-make. The first time it takes as long as a release build of the app. At the end
the files are in `target/installer`, and their size and SHA-256 on the screen:

| On      | File                               | What it is                                                                   |
| ------- | ---------------------------------- | ---------------------------------------------------------------------------- |
| Windows | `ferris-code-<version>-x64.msi`    | The package of Windows Installer, with both apps, their license and their icon |
| Windows | `ferris-code-<version>-setup.exe`  | A window that installs, updates and uninstalls, with the same MSI inside     |
| Linux   | `ferris-code_<version>_amd64.deb`  | The package for Ubuntu, Debian and those that come from them                 |
| Linux   | `ferris-code-<version>-linux-x64.tar.gz` | Both apps with `install.sh` and `uninstall.sh`, for all the others     |

Both apps are in each of them: the window is `ferris-code`, [the terminal app](terminal-app.md) `ferris-code-cui`.

Nothing has to be downloaded for it. The MSI is written with `msi.dll` and packed with `makecab.exe`, which every Windows has; the two
files for Linux are written by the tool itself.

## Make a release

1. Raise `version` in the `Cargo.toml` of the project. Windows replaces an older version with a newer one, never the other way
   around.
2. Run `cargo make installer` on Windows, and again on Linux. WSL is enough for it. Or let GitHub make them: in the **Actions** tab choose **Installers**, press
   **Run workflow**, pick the branch, and when it is done download the files from the page of that run. They stay there for 14 days.
3. Try each of them on a computer where the app was never built: install it, start it, uninstall it.
4. On GitHub, draft a release with a tag such as `v0.1.2`, attach the four files and paste their SHA-256.

**Build on the oldest Linux you want to reach.** The app needs the glibc of the system where it was built, or a newer one: built on Ubuntu 24.04 it needs
2.39. The package says so by itself, because `needs.rs` reads it from the program.

**With a certificate**, sign both apps for Windows first and hand them over with `cargo run -p installer -- --app <the signed app> --terminal-app <the other
one>`, then sign the MSI and the setup program. What isn't handed over is built. Without one, Windows warns those who open them.

**The names of your folders stay out.** A Rust program remembers where its code was when it was built, which would show the name of your account.
`cargo.rs` gives these folders other names, and sets `FERRIS_CODE_FOR_OTHERS`, so the app doesn't look for fonts in your project. A plain `cargo build --release` doesn't, so don't put that one on a release.

## What is where

| Path                      | What it does                                                                                    |
| ------------------------- | ----------------------------------------------------------------------------------------------- |
| `src/main.rs`             | The tool: builds the apps, has the files made, and says what came out                           |
| `src/cargo.rs`            | Builds programs for others                                                                      |
| `src/product.rs`          | The name, the version, the maker, and the code that ties all versions together                  |
| `src/linux/`              | `debian.rs` makes the package, `portable.rs` the archive, `files.rs` says which files go into both, `needs.rs` which libraries; `archive/` writes `ar` and `tar` |
| `linux/`                  | The menu entry, what the package does when it is installed, the profile for AppArmor and the two scripts of the archive |
| `src/windows/package/`    | The MSI: `programs.rs` has the two apps, `tables.rs` says how each table looks, `database.rs` writes them, `cabinet.rs` packs the files, `codes.rs` makes the codes |
| `src/windows/payload.rs`  | Puts the MSI into the setup program, and takes it out again                                     |
| `src/windows/setup/`      | The setup program: `steps/` goes from page to page and has their texts, `system/` asks Windows Installer and looks at what is there, `window/` draws the window with Direct2D |
| `src/bin/ferris-code-setup/` | Where the setup program starts                                                               |
| `windows/`                | Its manifest and pictures. The icon and the version come the same way as in the apps, from `crates/common/windows/` |

## On Windows

**The package** installs for one person, in `%LOCALAPPDATA%\Programs\ferris-code`, with a shortcut in the Start menu for each app. It asks for no
administrator and changes nothing for others on the computer.

- It adds that folder at the end of the `Path` of that person, so `ferris-code-cui` works in every new terminal, and takes only that folder out again when it is
  uninstalled. To try a change there, use another name than `Path` in `programs.rs`, and another product.

- `upgrade_code` in `product.rs` must stay the same forever: with it Windows finds the version that is already there. The code of
  the product is new in every package, so each one replaces the one before, even with the same version.
- What the app saves is never in the package, so nothing deletes it.
- The app is built with the C library inside (`+crt-static`). Without that it wouldn't start on a computer that never had Visual C++.

**The setup program** opens on the page that fits: install, update, install again, or only uninstall when a newer version is there. If one of the apps is open, it asks before
it closes them. What Windows Installer did the last time is in `%TEMP%\ferris-code-setup.log`.

In `windows/setup/`, `steps/` says what each page asks and does, and `window/` draws it: `frame/` opens the window and hears the mouse and the keys, `scene/` is the page on it.
The window looks like the start page of the app, but shares no code with it: the setup program has to be small and start on any computer.
The pictures in `windows/art` are taken from the app: `beach.jpg` is its beach, and `ferris.jpg` has the frames of four of its acts,
with their outline in `ferris-shape.png`. `ferris.rs` says where each act is on that sheet. When Windows is told not to show animations, nothing moves.

For scripts there are two switches:

| Command                                | What it does                      |
| -------------------------------------- | --------------------------------- |
| `ferris-code-…-setup.exe /quiet`       | Installs or updates, without a window |
| `ferris-code-…-setup.exe /uninstall /quiet` | Uninstalls, without a window |

They end with 0 when it worked, 170 when one of the apps is open, and another number when it didn't work. The MSI takes the usual switches of `msiexec`.

## On Linux

**The package** puts the apps in `/usr/bin`, for everybody on the computer. It asks for the libraries without which the app doesn't start, and recommends those it
can do without: a keyring, WebKitGTK, Poppler. Where AppArmor is new enough, it adds a profile for both that changes one thing: they may make the namespaces of which
[the sandbox](../systems.md#how-it-works-on-linux) is made. It leaves with the package.

**The archive** has the same files. `install.sh` puts them in `~/.local`, without `sudo`, and says if a library is missing; run again, it updates the app. It can't add the profile for
AppArmor, because that takes an administrator.

---

[All pages](../../README.md)
