# The shared types

`crates/common` is what the app and the service both know: how they talk, and what they talk about. The agent uses the same types, so nothing is
translated on the way. It does no work of its own and knows none of the other crates.

| Folder         | What it has                                                                                          |
| -------------- | ---------------------------------------------------------------------------------------------------- |
| `connection/`  | `protocol.rs` has every request and every event, `wire.rs` writes them as lines of JSON, `audience.rs` says who hears an event, `pipe/` opens the pipe, with a file for each system |
| `data/`        | Where the app keeps its files on each system, and the move from the time it was called rust-code      |
| `sessions/`    | `session/` has a session, its modes and what the agent asks; `message/` what is said in one, piece by piece, with `tool_call.rs` for what the agent did; `running/` what is at work: agents, their tasks and letters, processes |
| `providers/`   | Providers, models, how much they think, subscriptions and what was used                              |
| `project/`     | `files/` for folders and for files as the panel shows them, `git.rs` for changes and branches          |
| `prompts/`     | Agents and skills as the app lists them                                                              |
| `mcp/`         | MCP servers: what is known of one, and the form for a new one                                        |
| `web/`         | Search engines, what is seen of a page and what the agent wants to do there                          |
| `releases/`    | Whether there is a newer version                                                                     |
| `client/`      | What an app needs to talk to the service, see below. Only the apps have it, with the feature `client`  |
| `fake/`        | A folder for tests that is gone when the test ends. Only tests have it, with the feature `fake`        |

Next to `src/` is `windows/`: the icon, the name and the version that Windows shows for each program. The `build.rs` of the apps and of the setup program take them from there.

The types are used by their name alone, `common::Message`, whatever folder they are in.

## What the two apps share

The window and [the terminal app](terminal-app.md) show the same things in two ways. What doesn't depend on how it looks is in `client/`:

| Part               | What it does                                                                                     |
| ------------------ | ------------------------------------------------------------------------------------------------ |
| `connection.rs`    | Keeps the link to the service, and wakes the app when something came                             |
| `service_process/` | Starts the service and ends it with the app. `group/` has a file for each system                 |
| `store/`           | What came from the service: `news.rs` takes in each event, `open_session.rs` is a session that is open, `earlier.rs` what is known of its messages that are not here, `entered_plan.rs` notices that a sign-in just worked |
| `suggestions/`     | What was typed after `/` or `@`, and what fits it                                                |
| `words/`           | What is said to the user: greetings, what the agent does, what a permission is about             |
| `markdown/`        | Reads Markdown, and finds the names of files in an answer                                        |
| `code/`            | Gives code its colours, on a thread of its own                                                   |

## When you change it

- Both sides read what changes here, so build all of it: `cargo clippy --workspace --all-targets`.
- Raise `PROTOCOL` in `connection/wire.rs` when an older copy would misunderstand a message.
- Much of it is saved with the conversations too. Give a new field `#[serde(default)]`, or older files can't be read any more.
- Only what both sides need belongs here, or both apps. What one of them needs stays there.

---

[All pages](../../README.md) · Next: [The service](service.md)
