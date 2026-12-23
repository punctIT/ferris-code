# Working with the agent

## What it does, and when it asks

Choose a folder under the text box, say that you trust it, and ask. The agent lists files, searches them and reads
the parts it needs, changes files, runs commands, and shows every step.

It asks you first when it wants to:

- **change a file**: you see the difference before you agree;
- **run a command**: you see all of it, every time;
- open something **outside** the folder;
- read a **[web page](web-pages.md)**, or open it for you in the panel: you see its whole address;
- start an **[MCP server](mcp-servers.md)** that the project brings, or use a tool of one;
- open a file that may hold **secrets**, such as `.env` or a private key, even inside the folder.

You can say yes once, a longer yes, or no and what to do instead. The longer yes depends on the question: accept every
edit from now on, always allow exactly this command or this site in this project, or don't ask again in this session. The agent can
also ask you a question of its own, with answers to pick from.

> **A command you approve runs with your rights.** It can reach outside the folder and change anything you can. Read it
> before you agree, and more carefully before you always allow it.

## Modes

The mode under the text box says how much it may do by itself, and you can switch while it works:

| Mode                | Reads files | Opens web pages | Changes files | Runs commands |
| ------------------- | ----------- | --------------- | ------------- | ------------- |
| Ask before edits    | Yes         | Asks            | Asks          | Asks          |
| Auto-accept edits   | Yes         | Asks            | Yes           | Asks          |
| Plan mode           | Yes         | Asks            | No            | No            |

The agent never writes inside `.git` with its file tools.

## Plan mode

The agent looks around, asks what it needs to know and shows you a plan. The plan opens in the panel on the right, where it
is easy to read; the conversation keeps a row with its name, which opens it again. Nothing changes until you agree. You can say yes and be asked before each edit, yes and accept every edit, no, or write what should be different. After a yes it
starts working in the mode you picked.

## Thinking

Some models can think before they answer. When yours can, there is a small bulb next to its name under the text
box, and pointing at it shows the word. Click it to light it up or to turn it off, for quick, short answers. Some models
always think: for most of them the bulb then means more or less thinking, and for the few that can't change it stays lit. Models that can't think don't have one.

## Telling it something while it works

You don't have to stop the agent to tell it something. Write and send as usual: the
message waits above the text box, and the agent reads it before its next step. *Send now* stops only what it does at that
moment and gives it the message at once. Until it is read you can also edit it or take it away. When you stop the agent, the
messages that wait stay there, and you decide what to do with them.

## Long conversations

When a conversation no longer fits what the model can take, the agent first writes a summary of the
older part and goes on from there. You still see everything, with a **Summary** row where it happened; open it to read what
the model remembers. Type `/compact` to do it yourself. A summary is a request like any other, so it uses some of your limit.

## Commands in the background

Commands that run in the background, such as a server, stay in the *Processes* panel, where you can read what they print and
stop them. Stopping a command, or closing the app, also ends everything it started.

## Sessions

A session can be renamed (`F2`), pinned and deleted from its **…** menu, or with a right click in the list.

## Undo

Under an answer that changed files there is an **Undo** button. It puts those files back as they were before
the answer, together with what later answers changed. A file that you or a command changed since then is left alone,
and nothing a command did can be undone here.

## The panel on the right

It shows what goes on in the session: the environment, the providers, how full the conversation is, then the agents, the MCP
servers, the processes and the files that changed. Click the name of a list to hide it, and again to show it. Drag the edge of
the panel to make it wider, or very narrow to close it.

---

[All pages](README.md) · Next: [Agents](agents.md)
