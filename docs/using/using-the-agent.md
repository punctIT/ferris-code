# Working with the agent

## What it does, and when it asks

Choose a folder under the text box, say that you trust it, and ask. The agent lists files, searches them and reads
the parts it needs, changes files, runs commands, and shows every step.

It asks you first when it wants to:

- **change a file**: you see the difference before you agree;
- **run a command**: you see all of it, every time, and whether it stays in the [sandbox](#the-sandbox);
- open something **outside** the folder;
- **[search the web](panel/web-pages.md#searching)**: you see the words;
- read a **[web page](panel/web-pages.md)**, open it for you in the panel, or look at the one that is open there: you see its whole address;
- start an **[MCP server](extending/mcp-servers.md)** that the project brings, or use a tool of one;
- open a file that may hold **secrets**, such as `.env` or a private key, even inside the folder.

You can say yes once, a longer yes, or no and what to do instead. The longer yes depends on the question: accept every
edit from now on, always allow exactly this command or this site in this project, or don't ask again in this session. The agent can
also ask you a question of its own, with answers to pick from.

## What you always allow

What you always allow counts only in the project where you said it, and is kept there, in `.ferris/allowed.toml`:

```toml
locked-commands = ["pytest"]
online-commands = ["pip install -r requirements.txt"]
commands = ["npm run dev"]
sites = ["docs.example.com"]
tools = []
```

- `locked-commands` may run in the [sandbox](#the-sandbox), `online-commands` there and with internet, and `commands` without the sandbox.
- Delete a line and you are asked again. The agent can't change this file with its tools.
- It counts only for what **you** approved on **this** computer. When a project you downloaded brings such a file, or you copy the folder somewhere else, you are asked once more for each.
- Git doesn't see the folder. If you want to share it, delete `.ferris/.gitignore`; the others are still asked.

## The sandbox

Every command of the agent runs in a sandbox. It can work on your project, and nearly everything else on the computer is closed to it:

| In the sandbox                                       | What a command can do                                                                   |
| ---------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Files of the project                                 | Read and change them, but not `.git`, `.ferris` and the settings in `.claude`, `.idea` and `.vscode`, which start programs |
| Your other files: documents, keys, the browser, other projects | Nothing. It can't read, list, change or delete them. On Windows, what every account may open [stays open](#what-it-doesnt-protect-you-from) |
| Tools you installed, such as Python, Node or Rust    | Run them and read their files                                                           |
| The internet                                         | Nothing, until you say yes                                                              |
| Saved passwords, the clipboard, other programs and their windows | Nothing                                                                     |
| Variables that look like a key or hold one, such as `OPENAI_API_KEY` or an address with a password | They are left out                         |

It gets an empty home folder and a temporary folder of its own, one for each project, so what it keeps there never mixes with yours.

### When a command needs more

There is nothing wrong with a command that needs more, it only needs a yes:

- **The internet.** When a command tries to go online, you are asked *Can it use the internet?* After a yes it stays in the sandbox and goes on. For those known to need it,
  such as `pip install`, you are asked before they start. What is in the project could then be sent out, so look at what it is.
- **More than that**: `git commit`, Docker, a program with a window, an install for the whole computer. You see what stopped it and the question *Can I run it again without the
  sandbox?* After a yes the same command starts again from the beginning, with your rights. Some are known to need this, such as `docker` everywhere and `npm` on Windows, so
  you are asked only once, before they start.
- **After a no** it isn't asked again in this session, and the agent has to find another way.

You can turn the sandbox off for all commands under **Settings → General → Run commands in a sandbox**.

> **Read a command before you agree to run it without the sandbox**, and more carefully before you always allow it. There it can do anything you can.

### What it doesn't protect you from

No sandbox is perfect. This is what stays open in ours:

- **What it writes in the project is real.** A script, a build file or a test that it changed runs with your rights when you start it yourself later. Look at the
  changes first. A commit from the app is one of these: it runs the hooks of the repository, as git always does.
- **What a command prints goes to the model**, also when it is a file with secrets of the project, such as `.env`.
- **On Windows it can read what every account of the computer may read**, such as `Program Files`, most of the registry and often a second disk. In a few folders that every account may write to, such as parts
  of `C:\ProgramData`, it can write too.
- **On Windows it can read the variables you saved for your account**, the ones in *Edit environment variables for your account*. If you keep a key there, a command could print it. Keys you give to
  ferris-code are safe from this: they are with your saved passwords.
- **On Windows it can still ask for the address of a site**, although it can't connect to it. A program made for that could send out a few letters at a time this way.
- **A mistake in Windows, in Linux or in ferris-code** could open a way out. If you find one, [tell us](../../CONTRIBUTING.md#report-a-problem).

For code you don't trust at all, use another computer or a virtual machine.

### Good to know

- On Windows the first command in a big project waits a few seconds, once, while the folder is prepared. In the security settings of the project and of your tools you may see an
  entry called *Account Unknown*: that is the mark that lets these commands in, and it does nothing else.
- On Windows a server on your own computer, such as `localhost:3000`, is reached without a question. On Linux the sandbox has a network of its own, so a server
  needs the yes for the internet before you can open it.
- On Windows, programs of Git Bash don't start in the sandbox, and Node and Python can't talk to other programs they start, which `npm`, most web tools and `uvicorn --reload` do.
- On Linux the system has to allow it: [On Linux](where-it-runs/linux.md#the-sandbox) says when it doesn't.

## Modes

The mode under the text box says how much it may do by itself, and you can switch while it works:

| Mode                | Reads files | Opens web pages | Changes files | Runs commands |
| ------------------- | ----------- | --------------- | ------------- | ------------- |
| Ask before edits    | Yes         | Asks            | Asks          | Asks          |
| Auto-accept edits   | Yes         | Asks            | Yes           | Asks          |
| Plan mode           | Yes         | Asks            | No            | No            |
| Full auto           | Yes         | Yes             | Yes           | Yes           |

The agent never writes inside `.git` with its file tools.

### Full auto

The agent works to the end and asks nothing: no edits, no commands, no web pages, no MCP servers, nothing outside the folder, not even files that
may hold secrets. It has no questions of its own either; when something isn't clear it decides, and says so at the end.

The app asks you once, when you turn it on, and `Shift+Tab` never gets there by accident. A plan can start this way too. What stays the same:

- a command starts in the [sandbox](#the-sandbox), except those known to need more. It gets the internet when it wants it, and when the sandbox stops it, the agent decides whether to run it without. Nobody is asked;
- fields for passwords and cards on a page in the panel stay closed to the agent;
- `Esc` stops it at any moment, and [Undo](#undo) puts back the files it changed, but not what a command did.

> **Use it where you can get your work back**, such as a project in git with everything committed. A wrong command can delete files, and a page or a
> file the agent reads may try to tell it what to do.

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

![A plan opens on the right, the chance of rain is asked for and added, then the plan is approved and the agent makes the files it named](../images/films/agent/plan.gif)

This is true for its [helpers](extending/agents.md) too. Until you say yes, they can only look something up for the plan, and the agents that do the work start after it. If you ask for
agents in plan mode, the plan says who will do what.

## Pictures

Press `Ctrl+V` with a picture you copied, such as a screenshot, drop a file on the window, or choose **+ → Images…**. The
picture goes with your message, and a click on it later shows it whole. The agent can also open a picture of the project by itself.

The model has to be one that can see. When yours can't, the app says so under the text box, and the model only hears the name of
the picture. Big pictures are made smaller before they are sent.

### Pictures the model makes

Ask for one in a chat, such as *a sunset over the sea*, and it shows up in the answer. There are two ways, and both need a provider with
[models that make pictures](providers.md#who-makes-pictures):

- **Choose a model marked *makes pictures*** in the list of models. Everything you write to it is a wish for a picture. It works in chats, not in projects.
- **Keep the model you talk to.** When its provider also has one that makes pictures, your model asks that one by itself.

To change a picture, say what should be different: the last one goes with your words. A click makes it large, and there you can copy it or save it as a file.
Until you save it, it stays with the session and is deleted with it.

## Copying text

Drag over any text of the conversation and press `Ctrl+C`: answers, code, what a command printed, the changes in a file, your own messages. The
selection may go over several of them, and the page moves when you pull past its edge. Two clicks take a word, three a line.

A right click offers the same, and also the whole answer, message, code or output without selecting it.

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
far, and stays open for the next answers until you click again. Each conversation remembers its own choice, so opening it for a helper changes nothing in the main one. When the answer is ready, one row says how long it thought, and a click opens
the thoughts again. The conversation of a helper agent has the same menu.

Not every model tells its thoughts: [Providers](providers.md#who-shows-the-thoughts) says which ones do. For the others the menu shows only the steps.

## Telling it something while it works

You don't have to stop the agent to tell it something. Write and send as usual (`Enter` sends, `Shift+Enter` starts a new line): the message waits above the text box, and the agent
reads it before its next step. Nothing it does is stopped: the message is added to the conversation, and the agent does that too and finishes what it
had begun.

When it only waits for its helpers, it reads the message at once, while they go on. So you can ask for one helper, then for another, and both work side by side.
You can also [write to a helper](extending/agents.md#talk-to-one), in its own conversation.
*Send now* puts a message before the others and doesn't wait for a long command either: the command goes on in the background, and the agent reads what you wrote.

Until it is read you can also edit it or take it away. When you stop the agent, the messages that wait stay there, and you decide what to do with them.

## It looks back before it ends

Before the agent says that it is done, the app checks what it did. If something is missing, the agent goes on once more by itself:

- steps of its list that it never began;
- a command that failed after it changed something, such as a test;
- several changes in the code with nothing checked after them;
- words that announce something it then didn't do;
- agents that you asked for and it never started.

This check runs in the app, so it takes no time and no tokens. The model is asked again only when something is missing, and once at most for each message of
yours. A question to you, something you refused, and plan mode are left alone.

## Asking on the side

Type `/btw` and a question, such as `/btw what does this function return?`, to ask something without disturbing the work. A small chat opens
on the right and answers there, also while the agent is busy.

- It **knows the conversation** up to the moment you ask, so you don't have to explain anything again.
- **Nothing from it goes back**: the agent never sees your question or the answer, and its context stays as it was.
- It **only looks**: it can read files, search and open web pages, with the same questions as always, but it changes nothing and runs no commands.

Go on asking in the box at the bottom of that chat. The **+** next to its name starts another one, and the bin deletes it. To open one again later,
press **+** in the row of tabs. Side chats are saved with the session, stay out of the list on the left, and are deleted with it. They use the model of the session and
count towards your limit like any other question; `Esc` in the box stops only the side chat.

## Long conversations

A model remembers nothing between two steps, so every step sends it the conversation again. That is how all of them work. Most providers remember the part they
have already seen and charge much less for it: Settings → Usage shows how much that was. When a conversation fills three quarters of what its model can read,
the app makes room. So a model that reads a lot keeps the whole conversation much longer than a small one. **Context**, in the right panel, shows how close it is: at 100% it happens, and the number goes down again. In this order:

1. First goes what it can find again: a file it read twice, long results, and the text of files it wrote long ago.
2. If that isn't enough, the app keeps a log of the older steps, one short line for each: what was run and how it ended, what was changed, what was looked at.
3. Only in a very long conversation, when the log itself gets too long, the model writes a summary of it.

The first two cost nothing: no model is asked.

What matters is never left to the summary. The app itself keeps, word for word, **the beginning** (what you first asked for), your later messages, the
plan you approved, the list of steps and the names of the changed files. **The end**, meaning the last steps and your last question, stays as it was. Only when
these alone are too long for the model are they shortened too.

You still see everything, with a **Summary** row where it happened; open it to read what the agent goes on from. Type `/compact` to have the model write a summary
at any time. That is a request like any other, so it uses some of your limit.

A model on your own computer or network may be loaded with more or less room than last time. The app asks before each answer, so it uses exactly what there is.

With a small limit, such as the free plan of Groq, the agent also sends less with each step: of a page in the panel only the newest look, and
fewer tools until they are needed. A result that is still too long is cut in the middle.

## Commands in the background

Commands that run in the background, such as a server, stay in the *Processes* panel, where you can read what they print and
stop them. The agent goes on as soon as a server says at which address it is. Stopping a command, or closing the app, also ends everything it started.

## Long work

A build may take hours. The agent doesn't look every few minutes whether it is done: it goes on with what it can do meanwhile, then **sleeps, and uses no tokens**. It wakes up by itself and goes on when

- the command ends, well or not;
- a helper comes back, or writes to it;
- you write something.

Helpers do the same with their own commands, and the main agent sleeps until they are back. The line above the text box says what it waits for and for how long, and you are told that it finished only when all of it is done.

- A command that takes over two minutes goes on in the background by itself. It isn't stopped, unless the agent said how long it may take.
- A server never keeps the agent waiting.
- The command needs the computer: if you close the app it stops, and while the computer sleeps it stands still.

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

![A test fails: the agent finds two swapped digits, asks before it changes the file and before it runs the tests, then the change is read and committed on the right](../images/films/agent/failing-test-to-commit.gif)

It uses the git you have installed, with your name and your sign-in, and does only what you click. The agent commits only with
a command, and asks you like for any other.

## The panel on the right

It shows what goes on in the session: the environment, the providers, how full the conversation is, then the agents, the MCP
servers, the processes and the files that changed. Click the name of a list to hide it, and again to show it. Drag the edge of
the panel to make it wider, or very narrow to close it.

When something opens next to the conversation, such as [a file](panel/files.md), [a design](panel/ferris-studio.md), a plan, a [side chat](#asking-on-the-side) or a [web page](panel/web-pages.md), this panel closes to make room, and comes back when
you close that. You can open it yourself in between.

Everything that opens there can also fill the window: press the two arrows at the top right. The same button or `Esc` brings the
conversation back, and so does a question of the agent.

---

[All pages](../README.md) · Next: [Files and documents](panel/files.md)
