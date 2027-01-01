# Development

## What is where

| Path                                            | What it is                                            |
| ----------------------------------------------- | ----------------------------------------------------- |
| [crates/common](../../crates/common)               | Types shared by every crate, and the protocol         |
| [crates/ferris-code-gui](../../crates/ferris-code-gui) | The desktop app                                       |
| [crates/service](../../crates/service)             | The service: sessions, providers, consent, storage    |
| [crates/agent](../../crates/agent)                 | The agent: talks to models, uses tools, finds skills  |
| [crates/sandbox](../../crates/sandbox)             | Runs a command so that it reaches only its project: [its page](parts/sandbox.md) |
| [crates/ferris-code-cui](../../crates/ferris-code-cui) | The terminal app: [its page](parts/terminal-app.md)   |
| [crates/installer](../../crates/installer)         | Makes the files that others download: [its page](parts/installer.md) |
| [assets](../../assets)                             | The icon, images and the folder for fonts             |

[Architecture](architecture.md) explains how they work together, and has a page for each of them.

## Build and check

```sh
cargo run -p ferris-code-gui
```

On Linux you first need [a few packages](systems.md#build-it-on-linux).

Before you send a change:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

With [cargo-make](https://github.com/sagiegurari/cargo-make) installed, `cargo make ci` checks the formatting and runs clippy,
the build and the tests; [Makefile.toml](../../Makefile.toml) has the other tasks. The tests talk to a fake model on your own
computer: they need no key and no internet.

## Checks on GitHub

GitHub does this work for free, because the project is public. What it does is written in `.github/`:

| File                          | When it runs                                                       | What it does                                              |
| ----------------------------- | ------------------------------------------------------------------ | --------------------------------------------------------- |
| `workflows/checks.yml`        | For each pull request, and when `main` or a branch like `v0.1.2` changes | The format, clippy and the tests, on Windows and on Linux |
| `checks/rules.sh`             | With the checks                                                    | Finds comments, folders with too many files and files that are too long |
| `checks/links.pl`             | With the checks                                                    | Finds links in the documentation that lead nowhere         |
| `workflows/installers.yml`    | When someone presses **Run workflow** in the **Actions** tab       | Makes the [installers](parts/installer.md#make-a-release) for both systems |

When a test fails, its name and what it said stand on the page of the run, under **Annotations**.

You can run the two small ones too, on Windows from Git Bash:

```sh
bash .github/checks/rules.sh
perl .github/checks/links.pl
```

Both workflows name the version of Rust they use, so a new one, with new warnings, doesn't break them by itself. Raise `RUSTUP_TOOLCHAIN` in both
when you move to it.

## How to…

**Add something the user can do.** Add a variant to `Action` in `state/action.rs`, run it in
`app/actions/mod.rs`, and push it from a view with `cx.act(...)`.

**Show something that isn't built yet.** Never leave a button that does nothing. Push `Action::NotYet("its name")`: it opens
the “Not implemented yet” dialog, with the crabs at work. Take it out when the real thing is there.

**Add a tool for the agent.** Write `<name>.rs` in the folder of `tools/` where it belongs, with a `NAME`, a `spec` and what it does, then add it to `specs`, to
`Action`, `Look` or `Change`, and to `Action::read` in `tools/action/mod.rs`. If it touches a path, take it from the `Scene`: by
then the boundary was checked. If it changes something, leave it out of `specs` in plan mode. Say in `tools/toolbox/role.rs` whether
helpers get it. Keep the description short, because it is sent with every request.

**Add a `/` command to the app.** Add it to `AppCommand` in `state/composer/suggestions/app_command.rs` and say in `app/actions/messages/commands.rs` which `Action`
it stands for. In the terminal app it is one line in `desk/command.rs` and what it does in `desk/work/acting.rs`.

**Add a settings page.** Add it to `SettingsPage` in `state/settings/mod.rs`, write
a file in the folder of `views/settings/` where it belongs, with a `show` function, and connect it in `views/settings/mod.rs`.

**Add or change a colour.** Its values are in `assets/themes/ferris/theme.toml`, one for the dark side and one for the light. A new one also needs its name in `ui/theme/colors/palette.rs`, and in
`themes/format/colors.rs` the way it follows from the main three. Views read it with `color::<name>()`, which also follows the fade between themes.
The beach has its own table at the top of `views/home/backdrop/shaders/beach.wgsl`.

**Add a theme.** Make its folder in `assets/themes/`, as [the guide](../../assets/themes/guide.md) says, and name it in `themes/library/built_in.rs`.

**Add a menu.** Draw a button, pass its `Response` to `widgets::dropdown`, and fill it with
`widgets::MenuRow`s.

**Add a provider.** If its API looks like Groq's, add it to `KNOWN` in `providers/models/catalog.rs`, with a new
`ProviderKind` in `crates/common/src/providers/model.rs`. For another kind of API, write a module next to
`provider/apis/chat_completions/` and add it to `Api`. The settings page and the model picker follow.
Say which of its models think (`Thinking`), how to turn it on and off, and which levels of `Effort` each one has.

A provider that is paid with a subscription also says `plan` in `KNOWN`, and moves from the tab *API keys* to *Subscriptions*. Its sign-in goes next to `provider/plan/`;
add one only if the provider allows it for other apps.

Say too how a picture goes in, and whether the thoughts of earlier answers have to come back; `mistral/` is a good example.

**Add a search engine.** Add it to `SearchEngine` in `crates/common/src/web/search.rs`, say where its key comes from in `service/src/search/mod.rs`, and
write its question in `web/search/request.rs` and its answer in `web/search/answers.rs`.

**Make the installers.** Run `cargo make installer`, or `cargo run -p installer`: they end up in `target/installer`.
[The installer](parts/installer.md) says how it works and how to make a release.

**Change the icon.** Edit `assets/icon/icon.svg`, and `icon-small.svg` for the small sizes, where there is no room for details. Then make the PNG files
and `ferris-code.ico` from them.

**Try the app without a key.** Point Ollama's address in Settings → Providers at any server with the
same kind of API; `FakeModel` in `crates/agent/src/fake/` is one.

**Remember another setting.** If it is in `Prefs`, it is already saved. Otherwise add it to `Saved` in
`state/settings/saved.rs`, in both `of` and `restore`.

**Add an animation.** Write a function in the right folder under `mascot/animation/acts/`, then add the
act to `Act`, `length`, `at` and `for_state` in `acts/mod.rs`. Each state has exactly `PER_STATE` acts.

**Add an object for Ferris to hold.** Add it to `PropKind` in `mascot/animation/pose/mod.rs`, build it in
the file of `mascot/model/props/` where it belongs (`everyday.rs`, `tools.rs`, `toys.rs`, `signal.rs` or `festive.rs`), and connect it in `props/mod.rs`.

**Do something that each system does in its own way.** Make a folder with a `mod.rs`, a `windows.rs`, a `linux.rs` and a `missing.rs`, all with the same functions.
[Windows and Linux](systems.md) has the rule, and says where such folders are and how to add another system.

## Conventions

- The app is for projects in any language. What the model or the user reads never takes one for granted, not even in an example:
  small models take examples for orders.
- The code has no comments. Names should say what a thing does; what they can't say goes in [Architecture](architecture.md).
- `mod.rs` holds the entry point of a module. Helpers go in files next to it.
- **Every file belongs to a folder that says what it is about.** When a second subject shows up in a folder, each one gets its own folder, so files
  don't lie loose next to folders; one that stands for the module itself, such as `action.rs`, may stay. Names say what is inside
  without opening it: `rate_limits.rs` rather than just “limits”.
- **A folder has seven files at most, a file 350 lines.** `.github/checks/rules.sh` looks after both. A file that grows longer becomes a folder of the same name:
  `mod.rs` keeps what the others call, and each part gets a file of its own next to it, tests too.
- The same subject has the same name everywhere: the folders of `views/` are called like those of `state/`, and the tests follow the code.
- What only one system needs is never mixed with what another needs: each has [its own file](systems.md#the-rule).
- Items are private by default, `pub(super)` when a neighbour needs them.
- Imports come in groups, in this order: `std`, other crates, `crate`.
- Tests sit at the end of the file they test, or in `tests.rs` next to it when there are many.

---

[All pages](../README.md) · Next: [Architecture](architecture.md)
