# Your data

## Where it is

| What                         | Where                                                             |
| ---------------------------- | ----------------------------------------------------------------- |
| API keys, also of search engines; the variables, headers and sign-ins of your MCP servers; the sign-in of your ChatGPT plan | The credential store of your system (Credential Manager on Windows, the keyring on Linux), never in a file |
| MCP servers you added        | `mcp-servers.toml`, without their secrets                         |
| Conversations, helpers, what they wrote to each other, side chats | `sessions/`, one file each                               |
| Providers and their models, also [your own](providers.md#a-provider-of-your-own) | `providers.toml`, without the keys |
| Folders you trust            | `trusted.toml`; *Stop trusting it* in [Workspaces](using-the-agent.md#workspaces) takes one out |
| Commands, sites and tools you always allow | In the project itself: [`.ferris/allowed.toml`](using-the-agent.md#what-you-always-allow) |
| Which of those you approved on this computer | `approved-here.toml`, only fingerprints           |
| Servers of projects you let start | `allowed-servers.toml`, only fingerprints                    |
| Servers of projects you turned off | `servers-off.toml`                                          |
| Which search engine you use, and whether the agent may search | `search.toml`                 |
| Whether commands run in the [sandbox](using-the-agent.md#the-sandbox) | `command-lock.toml`   |
| Which models agents may use | `agent-models.toml`                                             |
| Pictures you sent, and those a model made | `pictures/`, one folder for each session, deleted with it |
| Files as they were before a change | `changes/`, one folder for each session, deleted with it    |
| What you used                | `usage.toml`, the last 7 days                                     |
| Theme, preferences, panels   | `settings.toml`                                                   |
| [Themes](themes.md) you added | `themes/`, one folder for each                                   |
| Whether to look for new versions, and the last one found | `releases.toml`                       |
| What the service did last    | `service.log`, without your messages or keys                      |
| Cookies, sign-ins and saved files of the [sites in the panel](panel/web-pages.md) | `browser/`, in a place of its own, see below |
| What the engine of [Ferris Studio](panel/ferris-studio.md) keeps for itself; the designs are in your project | `studio/`, next to `browser/` |

| Folder of                                | On Windows                           | On Linux                             |
| ---------------------------------------- | ------------------------------------ | ------------------------------------ |
| The files above                          | `%APPDATA%\ferris-code`              | `~/.config/ferris-code`              |
| The sites in the panel                   | `%LOCALAPPDATA%\ferris-code\browser` | `~/.local/share/ferris-code/browser` |
| What commands keep in the [sandbox](using-the-agent.md#the-sandbox), one folder for each project | `%TEMP%\ferris-code` | `/tmp/ferris-code-…` |

On Linux only your account can open them.

The sites in the panel are kept apart from your own browser; pages kept for later take 100 MB at most. To forget them all, quit ferris-code and delete their folder.

## When you uninstall it

Everything above stays, so that you find it again if you install the app later. To delete it too:

1. before you uninstall the app, take out the keys in **Settings → Providers**, and sign out under *Subscriptions*; later you find them in Credential Manager on Windows, or in the program for passwords on Linux, such as *Passwords and Keys*;
2. after that, delete the folders `%APPDATA%\ferris-code` and `%LOCALAPPDATA%\ferris-code`, on Linux `~/.config/ferris-code` and `~/.local/share/ferris-code`.

## What leaves your computer

- What you write in a conversation, and what the agent reads to answer it, goes to the provider you chose. With Ollama or Atomic
  Chat it stays in your network, as long as the model you pick runs there.
- Its helper agents use the same model, so nothing goes to another provider, until you [allow others](extending/agents.md#which-models-they-may-use).
- When the agent searches the web, the words go to the search engine you chose. You are asked first.
- When the agent reads or opens a [web page](panel/web-pages.md), the site sees the visit. You are asked first.
- When you let the agent look at the page in the panel or use it, the text of the page goes to the provider, and a picture of it when the agent asks for one. What is in password and card fields isn't part of that text, but a picture shows what you see.
- When you open a site in the panel, it sees the visit, as in any browser. Words you write instead of an address go to DuckDuckGo. On Windows the
  engine is the one of Microsoft Edge, and its SmartScreen may check addresses and files with Microsoft.
- A design in Ferris Studio sends nothing and loads nothing: its engine has no way to the network.
- What the agent asks an [MCP server](extending/mcp-servers.md) goes to that server. You are asked first here too. When you sign in to one, its
  site sees your visit and the name *ferris-code*.
- Once a day the app asks GitHub which version of ferris-code is the newest. GitHub sees the visit, and nothing about you is sent. Turn it off in **Settings → About**.
- When you push or change branches, git talks to the place your project comes from, as it does in a terminal.

ferris-code itself sends nothing else: it has no account and collects nothing about you.

## Files with secrets

The agent asks before it opens a file that may hold passwords or keys, such as `.env` or a private key, even inside the folder,
because what it reads goes to the model. A command in the [sandbox](using-the-agent.md#the-sandbox) can read such a file of the project, but none of
yours outside it, and it can't send anything without internet. One that you let run without the sandbox can read whatever you can, and send it anywhere.

---

[All pages](../README.md) · Next: [What it uses](performance.md)
