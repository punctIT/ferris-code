# Your data

## Where it is

| What                         | Where                                                             |
| ---------------------------- | ----------------------------------------------------------------- |
| API keys, and the variables and headers of your MCP servers | The credential store of your system (Credential Manager on Windows), never in a file |
| MCP servers you added        | `mcp-servers.toml`, without their secrets                         |
| Conversations                | `sessions/`, one file each                                        |
| Providers and their models   | `providers.toml`                                                  |
| Folders you trust            | `trusted.toml`; delete a line to be asked again                   |
| Commands you always allow    | `allowed-commands.toml`; delete a line to be asked again          |
| Sites you always allow       | `allowed-sites.toml`; delete a line to be asked again             |
| Servers of projects, and their tools, you always allow | `allowed-servers.toml` and `allowed-tools.toml` |
| Servers of projects you turned off | `servers-off.toml`                                          |
| Files as they were before a change | `changes/`, one folder for each session, deleted with it    |
| What you used                | `usage.toml`, the last 7 days                                     |
| Theme, preferences, panels   | `settings.toml`                                                   |
| What the service did last    | `service.log`, without your messages or keys                      |
| Cookies, sign-ins and saved files of the [sites in the panel](web-pages.md) | `browser/`, in a place of its own, see below |

The files are in `%APPDATA%\rust-code` on Windows, `~/.config/rust-code` on Linux and
`~/Library/Application Support/rust-code` on macOS.

The sites in the panel keep theirs in `%LOCALAPPDATA%\rust-code\browser`, apart from your own browser; pages kept for later take 100 MB at most.
To forget them all, quit rust-code and delete the folder.

## What leaves your computer

- What you write in a conversation, and what the agent reads to answer it, goes to the provider you chose. With Ollama or Atomic
  Chat it stays in your network, as long as the model you pick runs there.
- When the agent reads or opens a [web page](web-pages.md), the site sees the visit. You are asked first.
- When you open a site in the panel, it sees the visit, as in any browser. Words you write instead of an address go to DuckDuckGo. The engine is
  the one of Microsoft Edge, and its SmartScreen may check addresses and files with Microsoft.
- What the agent asks an [MCP server](mcp-servers.md) goes to that server. You are asked first here too.

rust-code itself sends nothing else: it has no account and collects nothing about you.

## Files with secrets

The agent asks before it opens a file that may hold passwords or keys, such as `.env` or a private key, even inside the folder,
because what it reads goes to the model. A command you approve doesn't have that limit: it can read whatever you can, and send it
anywhere.

---

[All pages](README.md) · Next: [What it uses](performance.md)
