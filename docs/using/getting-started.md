# Getting started

## Run it

You need [Rust](https://rust-lang.org/tools/install) 1.95 or newer. Get the code, then start the app:

```sh
git clone https://github.com/punctIT/ferris-code.git
cd ferris-code
cargo run --release -p ferris-code-gui
```

The app starts everything else it needs, and closes it again when you quit. Closing the window can also
hide the app in the tray, where it keeps working; use **Quit** in the tray menu to stop it.

ferris-code is developed on Windows. Linux and macOS have not been tested yet.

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

The fonts from the design are optional; [assets/fonts](../../assets/fonts/README.md) lists them. Without
them the app uses the fonts of your system.

---

[All pages](../README.md) · Next: [Providers](providers.md)
