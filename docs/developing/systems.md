# Windows and Linux

ferris-code is one app for both. Almost all of the code doesn't know which system it runs on. What has to know sits in a few modules, and
each system has files of its own there.

## The rule

A module that needs the system is a folder. `mod.rs` holds what both share and picks one of the files next to it:

```rust
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "windows")]
use windows as system;

pub use system::work_area;
```

- **One file, one system.** `windows.rs` has nothing for Linux in it, and the other way around. Both have functions with the same names, so
  the rest of the app calls them without asking where it runs.
- **What is the same stays in one place.** Only the part that differs moves into these files. `unix.rs` is for what Linux and macOS share.
- **Always `target_os`**, never `windows` or `unix`, so that one sees at once which systems are meant. It belongs in `mod.rs`. A single word that
  differs may stay where it is, as in `cfg!(target_os = "windows")`.
- **`missing.rs`** is what other systems get: it answers that the thing isn't there, and the app does without it.
- **Tests follow the code**: what is true for one system is in `tests/windows.rs` or `tests/linux.rs`.
- Libraries for one system are under `[target.'cfg(target_os = "…")'.dependencies]` in the `Cargo.toml` of the crate.

## Where they are

| Part                                    | Where                                          | On Windows                               | On Linux                                        |
| --------------------------------------- | ---------------------------------------------- | ---------------------------------------- | ----------------------------------------------- |
| Folders of the app                      | `common/src/data/`                             | `%APPDATA%`, `%LOCALAPPDATA%`            | `~/.config`, `~/.local/share`, only for the user |
| The pipe between app and service        | `common/src/connection/pipe/`                  | A named pipe                             | A socket in a folder only the user can open     |
| How much memory is free                 | `agent/src/machine/`                           | `GlobalMemoryStatusEx`                   | `/proc/meminfo`                                 |
| Running a command and stopping it       | `agent/src/project/commands/process/system/`   | PowerShell, in a job                     | A shell, in a process group                     |
| Commands stay in the project            | `agent/src/project/commands/project_lock/`     | A restricted token                       | Namespaces, with everything else read-only      |
| Finding the program of an MCP server    | `agent/src/mcp/transport/stdio/find_program/`  | Endings such as `.cmd`                   | As it is written                                |
| The signature of a ChatGPT sign-in      | `agent/src/provider/plan/rsa/`                 | CNG                                      | OpenSSL                                         |
| Asking for the keyring                  | `service/src/storage/safe/`                    | Always open                              | Secret Service, which may be locked or missing  |
| Windows, monitors, Ferris on the desktop | `platform/screen/`                            | Win32                                    | X11                                             |
| The tray                                | `platform/desktop/tray/`                       | `tray-icon`                              | StatusNotifierItem, with `ksni`                 |
| Choosing a file, showing it in its folder | `platform/desktop/file_dialog/`, `file_manager/` | Windows itself                       | The portal or `zenity`; the file manager over D-Bus |
| Ending the service with the app         | `platform/process/service_process/group/`      | A job object                             | A session, found again through `/proc`          |
| PDF files                               | `platform/pdf/`                                | The engine of Windows                    | Poppler                                         |
| Web pages and Ferris Studio             | `platform/web/`                                | WebView2, in `edge/`                     | WebKitGTK, in `webkit/`                         |
| Starting the window                     | `app/startup/system/`                          | DirectX 12                               | X11 first, Vulkan or OpenGL                     |
| Fonts                                   | `ui/theme/fonts/`                              | Segoe UI, Cascadia                       | Those that are installed                        |
| The installers                          | `installer/src/windows/`, `installer/src/linux/` | An MSI and a setup program             | A `.deb` and a `.tar.gz`                        |

`platform/`, `app/` and `ui/` are in `crates/ferris-code-gui/src/`, the others in `crates/`.

## How it works on Linux

**The lock on commands.** Before it becomes the command, the new process moves into a user and a mount namespace of its own (`walls.rs`). There the whole
file system is made read-only, then the project and a `/tmp` that belongs to it are opened again, and `.git` is closed. The sockets with which it could ask a
program outside to do the work (the service, `systemd`, the keyring, the session bus) are hidden. No privileges are needed and nothing has to be cleaned up: the
namespace is gone with its last process. `is_possible` tries it once with an empty command. Ubuntu allows such namespaces only to programs with an AppArmor profile, so
the `.deb` brings one.

**Pages in the panel.** WebKitGTK wants the main thread and its own loop, and it is a large library that not everybody has. So the page lives in a process of its own: the same executable,
started with an argument (`ROLE`), like the service. `webkit/orders.rs` has what the two say to each other, as lines of JSON; `wire.rs` is the end in the app, `helper/` the other one. The libraries are
opened when the helper starts (`library.rs`), so the app doesn't need them to run. The helper draws in an X11 window inside ours, and `shape.rs` cuts out the menus that lie above it.
`graphics.rs` turns off shared buffers where there is no graphics card for them, because then a page appears only after the mouse moves.

**Poppler** is opened the same way, the first time somebody looks at a PDF.

**Windows of the app.** `app/startup/system/linux.rs` asks for X11 even in a Wayland session, because only there a program may place its windows, look where the mouse is
and put a page inside its own window. `FERRIS_CODE_WAYLAND=1` starts it in Wayland itself, for trying things out.

**The keyring** can be locked. `safe/linux.rs` asks for it once when the keys are read, and again only when the user saves one. It waits a minute and a half at most, so
a question nobody sees doesn't stop the service.

## Build it on Linux

Besides [Rust](https://rust-lang.org/tools/install) you need a C compiler and OpenSSL. In Ubuntu:

```sh
sudo apt install build-essential pkg-config libssl-dev
cargo run -p ferris-code-gui
```

[On Linux](../using/linux.md#what-makes-it-better) has what the app uses when it is there.

On Windows you can use WSL for it. Keep a copy of the project in the file system of Linux, because building from `/mnt/c` is slow. The tests need no
screen. For the app itself, use an X server that draws only for you, such as `Xvfb` with a small window manager.

## Another system

macOS isn't there yet. Many modules have a `macos.rs` or a `unix.rs` already, but nobody has built it there, so that is the first step. After that, whatever says
`missing.rs` waits for a file of its own: the lock on commands, web pages, PDF files, Ferris on the desktop, the memory of the computer and the installer. It
doesn't have to come all at once: a pull request for one of these parts is a good start.

---

[All pages](../README.md)
