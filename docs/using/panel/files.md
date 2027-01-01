# Files and documents

What the agent makes opens next to the conversation: a click is enough, and you don't leave the app.

![A PDF opens next to the conversation, then a Word letter, a Markdown page and a picture, each in its own tab](../../images/films/panel/documents-and-side-chat.gif)

## Open one

- The agent wrote or changed a file: click its name in that row.
- The agent finished a document for you: the conversation has a card for it, and it opens by itself.
- An answer names a file: click the name.
- Any other file on your computer: **+ → File…** in the panel.

Every file has its own tab, and the tab shows the new version as soon as the agent changes the file.

## What it shows

| File                                   | How it looks                                                              |
| -------------------------------------- | ------------------------------------------------------------------------- |
| PDF                                    | Its pages, one under the other. `Ctrl` and the mouse wheel make them bigger |
| Word, `.docx` and `.dotx`              | Its text: headings, lists, tables, links and pictures                     |
| Markdown                               | As a page, or as it is written, with the button above it                  |
| Pictures                               | The picture. `Ctrl` and the mouse wheel make it bigger                    |
| HTML                                   | As it is written. The button above it shows it in [Ferris Studio](ferris-studio.md) |
| Everything else that is text           | With line numbers and colours, up to 5000 lines, and room to [write to the agent](#write-to-the-agent-about-a-line) |

Above a document there is a button that opens it in its own program, and above code one that shows it in its folder.

A Word document is shown for reading, not as it is printed: columns, headers, footers and exact places are left out. Text in a PDF can't be
selected here, and one with a password needs its own program. On Linux, PDF files need [Poppler](../where-it-runs/linux.md#what-makes-it-better).

## Write to the agent about a line

In a file of the project, point at a line of code and press the **+** next to its number. A small box opens under the line: write what should change there, such as *make this wider*, and send it.
The agent gets the name of the file, the number of the line and what stands in it, so you don't have to explain where it is.

![A note at line 4 of a weather report asks for a wider column, a second one at two other lines asks for whole degrees while the agent works, and both lines change in the open file](../../images/films/panel/notes-on-code.gif)

- **More lines**: pull the **+** down or up before you let go.
- **While the agent works** you can go on reading and writing notes. Each one waits like [any other message](../using-the-agent.md#telling-it-something-while-it-works), and nothing is stopped.
- **A small dot** stays at the lines you wrote about, until the file changes.
- `Esc` or the cross closes the box. If you press **+** at another line meanwhile, what you wrote goes there with you.

The note and the answer are in the conversation, like everything else you write.

## What the agent sees

Opening a file doesn't show it to the agent. It can read the text of a Word document when you ask about it, but not a PDF.

A file outside the folder of the session opens only after you say so in the panel. That is a yes for you, not for the agent, which still
asks before it reads there.

---

[All pages](../../README.md) · Next: [Ferris Studio](ferris-studio.md)
