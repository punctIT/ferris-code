# The crates

Each one has one job, and a page that says what is in every folder of it.

| Crate              | What it does                                                          | Uses                         | Read                                                    |
| ------------------ | --------------------------------------------------------------------- | ---------------------------- | ------------------------------------------------------- |
| `common`           | What the app, the service and the agent all know, and how they talk     |                              | [The shared types](../docs/developing/parts/common.md)  |
| `sandbox`          | Runs a command so that it reaches only its project                      |                              | [The sandbox](../docs/developing/parts/sandbox.md)      |
| `agent`            | Talks to the models and uses the tools they ask for                     | `common`, `sandbox`          | [The agent](../docs/developing/parts/agent.md)          |
| `service`          | Keeps sessions, providers and keys, and runs the agent                  | `agent`, `common`, `sandbox` | [The service](../docs/developing/parts/service.md)      |
| `ferris-code-gui`  | The window: shows it all and sends what you click                       | `common`, `service`          | [The desktop app](../docs/developing/parts/desktop-app.md) |
| `ferris-code-cui`  | The same in a terminal                                                  | `common`, `service`          | [The terminal app](../docs/developing/parts/terminal-app.md) |
| `installer`        | Makes the files that others download                                    |                              | [The installer](../docs/developing/parts/installer.md)  |

[Architecture](../docs/developing/architecture.md) says how they work together, [Development](../docs/developing/development.md) how to build them and what to keep to.
