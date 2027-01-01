# Getting started

## Install it

This is for Windows. If you use Linux, [On Linux](where-it-runs/linux.md#install-it) says how to install it there; the rest of this page is the same.

### On Windows

You need Windows 10 or 11, 64-bit. On [Releases](https://github.com/punctIT/ferris-code/releases) there are two files for it, and you need
only one of them:

| File                         | For whom                                                                        |
| ---------------------------- | ------------------------------------------------------------------------------- |
| `ferris-code-…-setup.exe`    | For everybody: open it and press **Install**                                    |
| `ferris-code-…-x64.msi`      | For those who install programs on many computers, with tools that want an MSI   |

![The setup program: Ferris waves on a beach at sunset, next to the button Install](../images/installer.png)

The app is installed only for you, in `%LOCALAPPDATA%\Programs\ferris-code`, so Windows doesn't ask for an administrator. You find
it in the Start menu. Next to it is [the same app for the terminal](where-it-runs/terminal.md): type `ferris-code-cui` in a new terminal. For that, the
folder of the app is added to your own `Path`, and taken out again when you uninstall it.

**Windows may say that it protected your PC.** It does that for every new program without a paid signature. If you downloaded the
file from the page above, press **More info**, then **Run anyway**. If you'd rather not, build it yourself, as below.

**To update it**, open the setup program of the newer version. **To uninstall it**, go to **Settings → Apps → Installed apps** in
Windows, or open the setup program again and press **Uninstall**. Your conversations and settings stay either way;
[Your data](your-data.md#when-you-uninstall-it) says how to delete them too.

If something goes wrong, the setup program shows what Windows said, and the whole story is in `%TEMP%\ferris-code-setup.log`.

## Build it yourself

You need [Rust](https://rust-lang.org/tools/install) 1.95 or newer, and on Linux
[a few packages](../developing/systems.md#build-it-on-linux). Get the code, then start the app:

```sh
git clone https://github.com/punctIT/ferris-code.git
cd ferris-code
cargo run --release -p ferris-code-gui
```

The app starts everything else it needs, and closes it again when you quit. Closing the window can also
hide the app in the tray, where it keeps working; use **Quit** in the tray menu to stop it. Meanwhile Ferris
walks along the bottom of your screen and tells you when an answer is ready. **Settings → Appearance** turns that off.

It isn't made for macOS. [Another system](../developing/systems.md#another-system) says what is missing there, for who wants to help.

## Your first task

1. Open **Settings → Providers** and connect a model. Groq has a free plan, and Ollama or Atomic Chat run on your own computer:
   [Providers](providers.md) says how to connect each one.
2. Press **New**, choose a folder under the text box and say that you trust it.
3. Write what you want, for example *Why does the login test fail?*, and send it.
4. Follow what the agent does. It asks you before it changes a file, runs a command or leaves the folder. Read what it wants to
   do, then answer.
5. Look at the changes in the panel on the right. If you don't like them, press **Undo** under the answer.

[Working with the agent](using-the-agent.md) goes on from here.

## Fonts

The app uses the fonts of your system. Choose others under **Settings → Appearance**, or in a [theme](themes.md). If you build it yourself, it can also have
the fonts of its design: [assets/fonts](../../assets/fonts/README.md) lists them.

---

[All pages](../README.md) · Next: [Providers](providers.md)
