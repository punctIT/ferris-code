# Development

## What is where

| Path                                            | What it is                                            |
| ----------------------------------------------- | ----------------------------------------------------- |
| [crates/common](../crates/common)               | Types shared by every crate, and the protocol         |
| [crates/rust-code-gui](../crates/rust-code-gui) | The desktop app                                       |
| [crates/service](../crates/service)             | The service: sessions, providers, consent, storage    |
| [crates/agent](../crates/agent)                 | The agent: talks to models, uses tools, finds skills  |
| [crates/rust-code-cui](../crates/rust-code-cui) | The terminal app (placeholder)                        |
| [assets](../assets)                             | Mascot images and the folder for fonts                |

[Architecture](architecture.md) explains how they work together.

## Build and check

```sh
cargo run -p rust-code-gui
```

Before you send a change:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

With [cargo-make](https://github.com/sagiegurari/cargo-make) installed, `cargo make ci` checks the formatting and runs clippy,
the build and the tests; [Makefile.toml](../Makefile.toml) has the other tasks. The tests talk to a fake model on your own
computer: they need no key and no internet.

## How to…

**Add something the user can do.** Add a variant to `Action` in `state/action.rs`, run it in
`app/actions.rs`, and push it from a view with `cx.act(...)`.

**Show something that isn't built yet.** Never leave a button that does nothing. Push `Action::NotYet("its name")`: it opens
the “Not implemented yet” dialog, with the crabs at work. Take it out when the real thing is there.

**Add a tool for the agent.** Write `tools/<name>.rs` with a `NAME`, a `spec` and what it does, then add it to `specs`, to
`Action`, `Look` or `Change`, and to `Action::read` in `tools/mod.rs`. If it touches a path, take it from the `Scene`: by
then the boundary was checked. If it changes something, leave it out of `specs` in plan mode. Say in `tools/role.rs` whether
helpers get it. Keep the description short, because it is sent with every request.

**Add a `/` command to the app.** Add it to `AppCommand` in `state/suggestions/app_command.rs` and say in `app/commands.rs` which `Action`
it stands for.

**Add a settings page.** Add it to `SettingsPage` in `state/settings/mod.rs`, write
`views/settings/<page>.rs` with a `show` function, and connect it in `views/settings/mod.rs`.

**Add or change a colour.** Edit the table in `ui/theme/palette.rs`: each row has a name, the dark value
and the light value. Views read it with `color::<name>()`, which also follows the fade between themes.
The beach has its own table at the top of `beach.wgsl`.

**Add a menu.** Draw a button, pass its `Response` to `widgets::dropdown`, and fill it with
`widgets::MenuRow`s.

**Add a provider.** If its API looks like Groq's, add it to `KNOWN` in `providers/catalog.rs`, with a new
`ProviderKind` in `crates/common/src/providers/model.rs`. For another kind of API, write a module next to
`provider/chat_completions/` and add it to `Api`. The settings page and the model picker follow.
Say which of its models think (`Thinking`), and how to turn it on and off.

**Try the app without a key.** Point Ollama's address in Settings → Providers at any server with the
same kind of API; `FakeModel` in `crates/agent/src/fake/` is one.

**Remember another setting.** If it is in `Prefs`, it is already saved. Otherwise add it to `Saved` in
`state/saved.rs`, in both `of` and `restore`.

**Add an animation.** Write a function in the right file under `mascot/animation/acts/`, then add the
act to `Act`, `length`, `at` and `for_state` in `acts/mod.rs`. Each state has exactly `PER_STATE` acts.

**Add an object for Ferris to hold.** Add it to `PropKind` in `mascot/animation/pose.rs`, build it in
`mascot/model/props/catalog.rs` (or `festive.rs`, for the announcements), and connect it in `props/mod.rs`.

**Support another system.** Write a file next to `platform/windows.rs` with the same functions, and
select it in `platform/mod.rs`. The web page in the panel is apart: write a `Browser` like the one in `platform/web/edge/` and select it in
`platform/web/mod.rs`.

## Conventions

- The app is for projects in any language. What the model or the user reads never takes one for granted, not even in an example:
  small models take examples for orders.
- The code has no comments. Names should say what a thing does; what they can't say goes in [Architecture](architecture.md).
- `mod.rs` holds the entry point of a module. Helpers go in files next to it.
- Items are private by default, `pub(super)` when a neighbour needs them.
- Imports come in four groups: `std`, external crates, `common`, `crate`.
- Tests sit at the end of the file they test, or in `tests.rs` next to it when there are many.

---

[All pages](README.md) · Next: [Architecture](architecture.md)
