# Working with the agent

## What it does, and when it asks

Choose a folder under the text box, say that you trust it, and ask. The agent lists files, searches them and reads
the parts it needs, changes files, runs commands, and shows every step.

It asks you first when it wants to:

- **change a file**: you see the difference before you agree;
- **run a command**: you see all of it, every time, and whether it can [write outside the project](#commands-and-the-folder);
- open something **outside** the folder;
- **[search the web](panel/web-pages.md#searching)**: you see the words;
- read a **[web page](panel/web-pages.md)**, open it for you in the panel, or look at the one that is open there: you see its whole address;
- start an **[MCP server](extending/mcp-servers.md)** that the project brings, or use a tool of one;
- open a file that may hold **secrets**, such as `.env` or a private key, even inside the folder.

You can say yes once, a longer yes, or no and what to do instead. The longer yes depends on the question: accept every
edit from now on, always allow exactly this command or this site in this project, or don't ask again in this session. The agent can
also ask you a question of its own, with answers to pick from.

## Commands and the folder

On Windows the commands of the agent can change files only in the project and in a temporary folder of their own; writing
anywhere else, or in `.git`, is refused. Some need more: an install, a build that fills a shared cache, `git commit`. The agent then asks
for that command to run without the limit, and the question says so. You can turn this off under **Settings → General → Keep commands
in the project**.

What to know about it:

- **It limits writing, not reading or the internet.** A command can still read what you can and send it somewhere.
- **It doesn't stop every deletion.** Windows lets a program delete a file outside the project if you could delete it yourself.
- The first command in a big project waits a few seconds, once, while the folder is prepared. In its security settings you may see an
  entry called *Account Unknown*: that is the mark that lets those commands in, and it does nothing else.
- Programs of Git Bash don't start inside the limit, so the agent asks to run those without it.

On Linux and macOS there is no such limit yet: a command you approve runs with your rights.

> **Read a command before you agree**, and more carefully before you always allow it. Without the limit it can change anything you
> can.

## Modes

The mode under the text box says how much it may do by itself, and you can switch while it works:

| Mode                | Reads files | Opens web pages | Changes files | Runs commands |
| ------------------- | ----------- | --------------- | ------------- | ------------- |
| Ask before edits    | Yes         | Asks            | Asks          | Asks          |
| Auto-accept edits   | Yes         | Asks            | Yes           | Asks          |
| Plan mode           | Yes         | Asks            | No            | No            |

The agent never writes inside `.git` with its file tools.

## Several sessions at once

Sessions don't wait for each other: start one, press *New* and start the next. The list on the left shows which ones are at work,
and a notice comes when one is ready or needs you.

Each session keeps its own model, mode, thinking and effort, also after a restart, so what you change in one changes nothing in the others. What you wrote
and didn't send stays in its session too. The *New* page has the choice for sessions to come, the same as **Settings → General**.

Sessions on the same provider share its limit, and two that work in the same folder see each other's changes.

## Plan mode

The agent looks around, asks what it needs to know and shows you a plan. The plan opens in the panel on the right, where it
is easy to read; the conversation keeps a row with its name, which opens it again. Nothing changes until you agree. You can say yes and be asked before each edit, yes and accept every edit, no, or write what should be different. After a yes it
starts working in the mode you picked.

## Pictures

Press `Ctrl+V` with a picture you copied, such as a screenshot, drop a file on the window, or choose **+ → Images…**. The
picture goes with your message, and a click on it later shows it whole. The agent can also open a picture of the project by itself.

The model has to be one that can see. When yours can't, the app says so under the text box, and the model only hears the name of
the picture. Big pictures are made smaller before they are sent.

## Thinking

Some models can think before they answer. When yours can, there is a small bulb next to its name under the text
box. Models that can't think don't have one.

**Effort** is how much a model thinks. When yours has levels, a click on the bulb opens the list:

| Choice                                          | What it does                                          |
| ----------------------------------------------- | ----------------------------------------------------- |
| *Off*                                           | Answers at once. Only for models that can stop thinking |
| *Auto*                                          | The model does what it does by itself                 |
| *Minimal*, *Low*, *Medium*, *High*, *Extra high*, *Max* | From quick and cheap to slow and careful      |

The list has only the levels your model knows; [Providers](providers.md#how-much-a-model-thinks) says which ones. More effort takes longer and uses
more of your limit. The little bars next to the bulb show the level. If you change the model, the
effort goes to the closest level the new one has. A model without levels has a simple switch: click to turn thinking on or off. For the few that can't
change it, the bulb stays lit.

**To see what it does behind**, click the words next to the crab while it works, such as *Thinking…*. A small menu opens with its thoughts and its steps so
far, and stays open for the next answers until you click again. When the answer is ready, one row says how long it thought, and a click opens
the thoughts again. The conversation of a helper agent has the same menu.

Not every model tells its thoughts: [Providers](providers.md#who-shows-the-thoughts) says which ones do. For the others the menu shows only the steps.

## Telling it something while it works

You don't have to stop the agent to tell it something. Write and send as usual: the
message waits above the text box, and the agent reads it before its next step. *Send now* stops only what it does at that
moment and gives it the message at once. Until it is read you can also edit it or take it away. When you stop the agent, the
messages that wait stay there, and you decide what to do with them.

## Long conversations

When a conversation no longer fits what the model can take, the agent first writes a summary of the
older part and goes on from there. You still see everything, with a **Summary** row where it happened; open it to read what
the model remembers. Type `/compact` to do it yourself. A summary is a request like any other, so it uses some of your limit. It is kept only
when the model can go on from it.

With a small limit, such as the free plan of Groq, the agent also sends less with each step: of a page in the panel only the newest look, and
fewer tools until they are needed. A result that is still too long is cut in the middle.

## Commands in the background

Commands that run in the background, such as a server, stay in the *Processes* panel, where you can read what they print and
stop them. Stopping a command, or closing the app, also ends everything it started.

## Sessions

A session can be renamed (`F2`), pinned and deleted from its **…** menu, or with a right click in the list.

The list groups the sessions by folder. The **+** next to the name of a folder starts a new session there. The bin, which appears when you
point at the name, deletes all sessions of that folder, after it asks you; pinned ones stay, and so do the files of the project.

## Workspaces

**Workspaces**, in the list on the left or with `/workspaces`, shows every folder you work in, the last used first, with its branch and how
many sessions it has. Click one to see its sessions. The **+** starts a new session there, and *Open folder…* adds another folder.

The **…** menu of a folder can also:

- show it in the file manager, or copy its path;
- **stop trusting it**: an agent at work there stops, and none opens anything in it until you trust it again, and what you always allowed in it is forgotten. Its sessions stay, to be read;
- **remove it**: its sessions are deleted, after it asks you, pinned ones too, and so is the trust. The files in the folder stay as they are.

A folder that was moved or deleted says *not found*. It can still be opened to read its sessions, or removed.

## Undo

Under an answer that changed files there is an **Undo** button. It puts those files back as they were before
the answer, together with what later answers changed. A file that you or a command changed since then is left alone,
and nothing a command did can be undone here.

## Git

The **Git** tab of the panel, or a click on the branch, shows what you changed since the last commit. Choose the files, write what you
did and press **Commit**. From there you can also start a branch, change to another one, push, and open the page of a new pull request
in your browser, for GitHub, GitLab, Bitbucket and Codeberg.

It uses the git you have installed, with your name and your sign-in, and does only what you click. The agent commits only with
a command, and asks you like for any other.

## The panel on the right

It shows what goes on in the session: the environment, the providers, how full the conversation is, then the agents, the MCP
servers, the processes and the files that changed. Click the name of a list to hide it, and again to show it. Drag the edge of
the panel to make it wider, or very narrow to close it.

When something opens next to the conversation, such as [a file](panel/files.md), [a design](panel/ferris-studio.md), a plan or a [web page](panel/web-pages.md), this panel closes to make room, and comes back when
you close that. You can open it yourself in between.

Everything that opens there can also fill the window: press the two arrows at the top right. The same button or `Esc` brings the
conversation back, and so does a question of the agent.

---

[All pages](../README.md) · Next: [Files and documents](panel/files.md)
