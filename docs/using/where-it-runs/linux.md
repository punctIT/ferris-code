# On Linux

It is the same app as on Windows, with the same pages, agents and settings. This page has what is different: how to install it,
what it needs from your system, and what depends on your desktop.

> **The Linux version is new.** It was built and tried on Ubuntu 24.04, without a graphics card. If something looks or works
> differently on your desktop, [tell us](../../../CONTRIBUTING.md#report-a-problem).

## Install it

You need a 64-bit system with glibc 2.39 or newer: Ubuntu 24.04, Debian 13, Fedora 40, or later ones. On
[Releases](https://github.com/punctIT/ferris-code/releases) there are two files for Linux, and you need only one of them:

| File                                  | For whom                                                                     |
| ------------------------------------- | ---------------------------------------------------------------------------- |
| `ferris-code_…_amd64.deb`             | Ubuntu, Debian and those that come from them. It brings what the app needs   |
| `ferris-code-…-linux-x64.tar.gz`      | Every other system, or when you don't want to use `sudo`                     |

**The package:**

```sh
sudo apt install ./ferris-code_*_amd64.deb
```

`sudo apt remove ferris-code` uninstalls it.

**The archive** installs the app only for you, in `~/.local/bin`:

```sh
tar -xf ferris-code-*-linux-x64.tar.gz
cd ferris-code-*/
./install.sh
```

At the end it says if a library is missing. To update the app, do the same with the newer version. `./uninstall.sh` takes it out.

Your conversations and settings stay either way; [Your data](../your-data.md#when-you-uninstall-it) says how to delete them too.

## What makes it better

The app starts without these, and tells you when one is missing. The package asks for them; with the archive you install them yourself:

| For                                          | What it takes, and its name in Ubuntu                                   |
| -------------------------------------------- | ----------------------------------------------------------------------- |
| Keeping your API keys                        | A keyring: `gnome-keyring`, `kwalletmanager` or `keepassxc`             |
| [Sites](../panel/web-pages.md) and [Ferris Studio](../panel/ferris-studio.md) in the panel | WebKitGTK 4.1: `libwebkit2gtk-4.1-0` |
| [PDF files](../panel/files.md) in the panel     | Poppler: `libpoppler-glib8t64`                                          |
| Choosing a folder or a file                  | `xdg-desktop-portal` with the part for your desktop, or `zenity`        |
| Drawing with the graphics card               | `mesa-vulkan-drivers`, or the driver from the maker of your card        |

**Without a keyring no key is kept**, because the app never writes one in a file. When the keyring is locked, your system asks for its
password once. If you say no, the app starts without your keys; start it again to be asked again.

**Without a graphics card** the processor draws everything, and it has a lot to do. Turn on **Settings → Appearance → Reduce motion**.

## The sandbox

As on Windows, the commands of the agent run in a [sandbox](../using-the-agent.md#the-sandbox). Here it is closer still: your other files, other programs and the sockets of the
system aren't there at all, nor are the logs and the mail, the rest of the system can only be read, and without your yes it has no network, not even for the names of sites.

The system has to allow it: Ubuntu 24.04 lets only programs it knows do this. The package tells it about ferris-code; the archive can't.
If **Settings → General** has no *Run commands in a sandbox*, your system doesn't allow it, or you started the app as `root`. A command you agree to can then reach
everything you can. The question says so each time.

## What depends on your desktop

- **The tray.** Some desktops have none, and GNOME needs an extension for it. Ubuntu has it already. Without a tray, closing the window
  quits the app.
- **Ferris on the desktop** needs a tray, to come out, and a desktop that can show see-through windows. Most can.
- **Wayland.** The app runs through XWayland, which nearly every desktop has. In Wayland itself a program can't place its windows, so there would be no
  Ferris on the desktop and no sites in the panel. Without XWayland the app starts in Wayland, without those two.
- **Notices** are shown by the app in the corner of the screen, as on Windows, not by your desktop.

## Start it from a terminal

`ferris-code` starts it, or brings its window to the front if it is already open. `ferris-code-cui` is [the app without a window](terminal.md): it is in both
files, and works over SSH too.

---

[All pages](../../README.md) · Next: [Providers](../providers.md)
