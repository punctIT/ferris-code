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
| The sandbox for commands                | `agent/src/project/commands/project_lock/`     | A restricted token, in a job without internet | Namespaces, with a root of their own       |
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

## The sandbox on Windows

Two things keep a command in, a token and a job. Neither needs an administrator, a driver or another account.

**The token** (`windows/access/token.rs`) is a copy of the user's, without its privileges and with a second list of names. Windows then checks everything twice: once for the user and once for that list, and both have to be
allowed. On the list are:

- the mark of the project, a SID no account has, made from its path. `folder.rs` puts it on the project and on the temporary folder, with the right to change files. `.git` and `.ferris` get an entry that says no, and `.git` is
  held open meanwhile, so it can't be renamed away;
- the mark of all commands, which may read the tools of the user (`readable.rs`);
- `Users`, `RESTRICTED` and `Everyone`, without which no program starts.

The user isn't on it, nor the SID of the sign-in. So whatever belongs only to the user is closed: files, the registry for writing, other processes, saved passwords, the pipe of the service, the scheduler, and the programs that would start something for it.

**The job** (`room/limits.rs`) already holds the command and everything it starts. It also forbids using windows and handles from outside, the clipboard and the settings of the system, and lets out one byte a second. That is too little
for a connection, so there is no internet, but it doesn't touch what stays on this computer, such as `localhost`. Taking this limit off is what a yes to the internet does, while the command runs.

What else is in `room/`:

- `desktop.rs` gives commands a window station and a desktop of their own, so they never see the user's, or its keys and its clipboard. A window that opens there would be seen by nobody, so `window_of` finds it and the user is asked.
- `internet.rs` finds connections that wait for an answer which can't come.
- `names.rs` lets the programs of a command share locks with each other by name, as `cargo` and `rustc` do. New names in the session of the user get an entry for the group of whoever made them, and commands have a group of
  their own there (`Users`). Where the group of the user holds other people too (`access/group.rs`), this would open the user's names to them, so it stays off, and `needs/` has `cargo` ask to run without the sandbox.

What it can't do:

- *Files that every account may read* can be read, because `Users` and `Everyone` are on the list. The same goes for the few folders that every account may write to.
- *Names of sites* are looked up by a service of Windows, for the command, and `ping` is sent by the system. So a few letters can get out inside the name that is asked for.
- *Names of locks and shared memory* can be made before another program makes them, though not opened when they exist.
- *Pipes* that Node and Python make for their children let in only the user, so these children can't talk to them (`spawn EPERM`, `WinError 5`). That is why `npm`, tools built on it and `uvicorn --reload` are on the list of those that never work inside, next to `docker`
  and the programs of Git Bash.

The tests in `project_lock/tests/windows/` try each way out, and every one has to fail.

## How it works on Linux

**The sandbox** (`project_lock/linux/`). Before it becomes the command, the new process moves into namespaces of its own (`walls/`): for users, mounts, processes, messages and the name of the computer, and one for the network when it has no internet.
Its root is a new one, made from an empty folder in memory: `seen.rs` lists what is put there, and all of it can only be read, except the project and its own home and `/tmp`. The home of the user is there with only the tools in it, and `.git` is closed. What isn't on the list doesn't exist for the command, such
as the sockets with which it could ask a program outside to do the work: the service, `systemd`, the keyring, Docker, the session bus. A command that looks for a file of the user is told *No such file*, so `hidden.rs` compares what it named with what is really there: when only the sandbox hides it, the user is asked.

Then it gives up all its rights over the namespace, and `calls.rs` sets a `seccomp` filter without the calls of the kernel that no build needs and that were a way out before. The first process of the namespace is a small one that only
waits for the others; `hide_what_it_knows` keeps them from reading its memory, which began as a copy of the service. Nothing has to be cleaned up: everything is gone with the last process.

`localhost` works inside, but it is another one than the user's, so a server that somebody should open needs `Online`.

`is_possible` tries all this once with an empty command. Ubuntu allows such namespaces only to programs with an AppArmor profile, so the `.deb` brings one. As `root` there is no sandbox.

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
`missing.rs` waits for a file of its own: the sandbox for commands, web pages, PDF files, Ferris on the desktop, the memory of the computer and the installer. It
doesn't have to come all at once: a pull request for one of these parts is a good start.

---

[All pages](../README.md)
