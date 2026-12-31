# In the terminal

ferris-code also has an app that runs in a terminal. It uses the same sessions, models, keys and permissions as the window, so you can begin
in one and go on in the other. Both can be open at the same time.

![A session in the terminal: sessions on the left, the conversation with a changed file in the middle, the details and a tiny Ferris on the right](../../images/screens/terminal/session.png)

## Start it

It comes with the app: [install it](../getting-started.md#install-it), open a new terminal in the folder of your project and type

```sh
ferris-code-cui
```

It works in the folder where you start it; `ferris-code-cui path/to/your/project` takes another one. The first time you open a folder it asks whether you
trust it, like the window does. On Windows it is in the Start menu too, as **ferris-code in the terminal**; there you choose the folder afterwards.

If the terminal doesn't know the command, it was open before you installed the app: close it and open another. On Linux, after `install.sh`, the folder
`~/.local/bin` has to be in your `PATH`.

From the code you start it with `cargo run --release -p ferris-code-cui -- path/to/your/project`.

If you have no model yet, open **Settings → Providers and keys**, choose a provider and paste its key. The key goes into the safe store of
your system. [Providers](../providers.md) says where to get one.

## Code and chats

Like in the window, **Code** has the sessions that work in a folder and **Chat** has the ones that only talk, without your files. The two names stand above
the list on the left: press one to go there. `F6` does the same when the list is hidden, and so do `/chat` and `/code`.

![A chat in the terminal: Chat is chosen above the list on the left, and the answer has the whole width because a chat has no details](../../images/screens/terminal/chat.png)

- Each side remembers which session you had open, so you can ask something in a chat and go back to where you were.
- An agent goes on working while you are on the other side. A sign next to its name says how it is: `●` works, `?` asks you something, `✓` is done.
- A chat has no folder, no panel on the right and no question about edits. A model that can't use tools can answer there too.

## The keys

| Key                              | What it does                                                        |
| -------------------------------- | ------------------------------------------------------------------- |
| `Enter`                          | Sends the message                                                   |
| `Shift+Enter`, `Alt+Enter`       | Starts a new line; a `\` at the end of a line followed by `Enter` does it too |
| `Esc`                            | Stops the agent, or goes back                                       |
| `F6`                             | Goes to your chats, or back to your code                            |
| `Shift+Tab`                      | Changes [what the agent asks you about](../using-the-agent.md)         |
| `/` and `@`                      | Show the commands and skills, and your [agents](../extending/agents.md) |
| `PageUp`, `PageDown`             | Move through the conversation                                       |
| `Tab`                            | Goes to the next panel; the arrows choose there and `Enter` opens   |
| `Ctrl+T`                         | Shows or hides what the model thinks                                |
| `Ctrl+C`                         | Copies what is selected, clears the text box, or closes the app when you press it twice |
| `Ctrl+Q`                         | Closes the app                                                      |

The row at the bottom has the keys you need most, the row at the top has menus with everything else, and `F1` lists it all.

**The mouse works too.** Press what you want to open, drag over text to copy it, and drag the edge of a panel to make it wider.

**The panel on the right** shows how full the context is, the tasks, the agents, the changed files, the programs that run and the MCP servers.
All of them are always there; one with nothing in it says "none". Press the name of a part to fold it.

**When the agent asks something**, the question stands where the text box was. Press the number of an answer, or write what it should do
instead.

## Small or plain terminals

- The panels make room for the conversation. Both stand next to it from 145 columns on. A smaller terminal has one of them: the details
  in a session, the sessions on the page of a new one. Below about 95 columns there is only the conversation. `F8` and `F9` turn the sessions and the details on and off.
- The colours need a terminal that can show all of them, such as Windows Terminal, and most terminals on Linux.
- **On Linux** a terminal can't tell `Shift+Enter` from `Enter`. Use `Alt+Enter` or the `\`. Paste with `Ctrl+V`: when the terminal itself pastes, signs
  such as `“`, `…` and `—` get lost.
- The app and its service take about 10 MB of memory. While Ferris moves they need one to two percent of one core, and nothing once he rests.
- `/theme` changes between dark and light.

## Ferris

![A new session: Ferris on the beach at sunset with hearts above him, the text box under him](../../images/screens/terminal/new-session.png)

He lives on the beach of a new session, where each mood has a few scenes that take turns. In a session he is tiny, one row high, and walks about under the
details. Press him and see what he does.

![The conversation while the agent works: under the last message stands a tiny Ferris, and beside him what the agent does and for how long](../../images/screens/terminal/working.png)

While the agent works he comes into the conversation, under the last message, and moves his claws. When you scroll up he waits above the text box.

When you do nothing for a while he falls asleep, and everything on the screen rests until the next key. `/motion` lets him sit still, which also helps over a slow
connection: while he moves, about 40 KB a second go to the terminal, and 100 to 200 on the beach.

## What only the window has

Web pages, documents, notes on a line of code, git, Ferris Studio and themes of your own need the window. So does adding a provider or an MCP
server of your own; the terminal shows the ones you have, and turns servers on and off.

---

[All pages](../../README.md) · Next: [Files and documents](../panel/files.md)
