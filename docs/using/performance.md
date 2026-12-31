# What it uses

App and service together. The model ran on another computer, so its own memory isn't counted here.

| What it was doing                             | Memory in Task Manager | Private memory | Processor |
| --------------------------------------------- | ---------------------: | -------------: | --------: |
| New session page, with its moving background  |                  98 MB |         206 MB |     0.92% |
| Answering, with one file read                 |                  99 MB |         239 MB |     1.03% |
| Three helper agents at work                   |                  98 MB |         238 MB |     0.75% |
| Session open, nothing to do                   |                 101 MB |         243 MB |     0.14% |
| Minimized                                     |                 100 MB |         243 MB |     0.02% |
| In the tray, with Ferris on the desktop       |                 101 MB |         244 MB |     0.43% |

These are averages, with a sample every half a second, for 12 to 200 seconds each. *Memory in Task Manager* is what
is in RAM and belongs only to the app; *private memory* also counts what it reserved without using it now. The
processor is a share of the whole computer, which has 16 logical processors: 1% is about a sixth of one of them.
Memory of the graphics card isn't counted. The service alone never went over 4.7 MB of private memory.

For comparison, the Claude desktop app on the same computer, minutes later:

| What it was doing                             | Memory in Task Manager | Private memory | Processor |
| --------------------------------------------- | ---------------------: | -------------: | --------: |
| Waiting, no session at work                   |               1,198 MB |       2,499 MB |     0.13% |
| One session at work                           |               1,212 MB |       2,517 MB |     1.38% |

The two were not doing the same thing, so read it as an order of size, not as a race. Claude had three sessions open, one
of them long, and does more than this app; ferris-code had one short session.

Measured once, on 22 December 2026: release build of version 0.1.0, Windows 11, Ryzen 7 7435HS, 24 GB of RAM, GeForce RTX
4050 Laptop, with `qwen2.5-coder-14b-instruct` (Q5_K_M) in Atomic Chat.

## The graphics card

What moves on the screen is drawn less often when nobody would see the difference: 30 times a second while the agent works, 15 for the sea and
the sky alone, twice for the text cursor. A minute after you last touched the mouse or the keyboard, the sea stands still.

| What was on the screen                      | Before                      | Now                         |
| ------------------------------------------- | --------------------------: | --------------------------: |
| The agent works                             | 14.7%, 70 pictures a second |  1.8%, 30 pictures a second |
| The same, without Ferris                    | 13.3%, 70 pictures a second |  5.0%, 30 pictures a second |
| New session page                            | 16.9%, 70 pictures a second |  4.1%, 30 pictures a second |
| The same, without Ferris                    | 12.5%, 30 pictures a second |  2.8%, 16 pictures a second |
| The same, without Ferris, nobody there      |                             |  0.2%, 2 pictures a second  |
| Session open, nothing to do                 |                             |  0.3%, 2 pictures a second  |

The share of the graphics card, measured on 24 December 2026 in a test build, on the same computer, in a window of 1800 × 1080 on a screen with 144 Hz, 3 seconds
for each row. An empty place was not measured. The card slows itself down when it has little to do, and then the same work is a larger share: that is why a row without Ferris can be higher
than the one with him.

## 64 agents at once

160 small tasks on a [shared list](extending/agents.md#a-shared-list-of-tasks), done by 64 agents in 36 seconds:

| Part of the app             | More memory than with nothing to do | Of one logical processor |
| --------------------------- | ----------------------------------: | -----------------------: |
| The service, with 64 agents |                               10 MB |                       8% |
| The window                  |                               11 MB |                      14% |
| The window, with `/team`    |                               12 MB |                      23% |

Measured on 24 December 2026 in a test build, with a pretend model that writes four words a second for each agent, so it says what the app costs and not how fast a real model
is. The commands that agents run, such as a build, use much more than the agents: only as many run at once as there are cores.
The service sends only the words of the conversations that are open. With 64 agents that write 40 words a second each, that is about 16% less work for it, and 10% less for the window.

## Long conversations

A long conversation costs little more than a short one, because messages far from the screen are not drawn. This is how much of one logical processor
the app used while an answer was being written:

| Questions in the session | Drawing all of them | Drawing what is near the screen |
| ------------------------ | ------------------: | ------------------------------: |
| 1                        |                 37% |                             28% |
| 40                       |                 88% |                             31% |
| 160                      |                 98% |                             40% |

Measured on 23 December 2026 in a test build, which is slower than the real one, so compare the columns and not the numbers themselves.

A conversation opens with its last messages. Scroll up and the earlier ones come, a page at a time; scroll down again and those far above are let go. Nothing is lost: all of it stays on
the disk. The ten conversations you opened last stay in memory, and so does every one where an agent works. This is what it takes to open 30 conversations one after another, each with 80
questions and 1.4 MB on the disk:

| What was measured                          | All of it at once | In pages |
| ------------------------------------------ | ----------------: | -------: |
| Until a conversation is on the screen      |            0.35 s |   0.08 s |
| The service, in Task Manager               |             56 MB |    22 MB |
| The window, in Task Manager                |            154 MB |   109 MB |

Measured on 26 December 2026, also in a test build.

## Code in an answer

To colour code, the app prepares patterns for each language it meets, and they are heavy: about 20 MB for JavaScript and 60 MB for TypeScript. They are now prepared on another
thread, so the window never waits for them, and a minute after the last new code they are let go. The colours are the same.

| What was happening                                                   | Before |    Now |
| -------------------------------------------------------------------- | -----: | -----: |
| The longest wait for the window, when code in four languages appears |  1.4 s | 0.04 s |
| Of one logical processor, while 300 lines of code are written        |    79% |    29% |
| Memory in Task Manager, a minute after that                          | 221 MB |  99 MB |
| Private memory, a minute after that                                  | 334 MB | 184 MB |
| Private memory of the New session page                               | 191 MB | 164 MB |

The last row is about the graphics card: the app asks it for as much as it uses, not for the most it could. Measured on 24 December 2026 in a test build, on the same computer,
once for each version.

## What is sent to the model

No model is asked anything before you write, and none is asked for a title. Each step of the agent is one request. One more is made only for a summary, when a conversation gets too long, and for a last look, when something was left undone. This is what is in a request, in tokens:

| Part                                                              | In a project | In plan mode | In a chat without a folder |
| ----------------------------------------------------------------- | -----------: | -----------: | -------------------------: |
| How to work                                                       |          870 |          870 |                        260 |
| The tools, 16 or 12 of them                                       |        1,710 |        1,170 |                          0 |
| The date and what is in the project folder, in the first message  |   20 to 150  |   20 to 150  |                          0 |

Two more tools, for agents that work together, are added when you ask for agents or the first one starts.

After that come your own rules, such as `AGENTS.md`, if there are any, and the conversation: what you wrote, what the model answered, what it read. The first two rows are the same each time, so the
provider remembers them, together with the conversation so far.

Some things can be long, so they have a limit:

| Part                                              | Most, in tokens |
| ------------------------------------------------- | --------------: |
| What a command printed                            | 2,500, or 5,000 when it failed |
| A piece of a file, or of a web page               |           8,000 |
| Tools of [MCP servers](extending/mcp-servers.md)  |           4,000 |
| Your rules                                        |           6,000 |

A model with a small window gets less of each. Counted on 28 December 2026, with four letters for a token; each provider counts a little differently.

## Sites in the panel

A [site in the panel](panel/web-pages.md) needs a browser engine, which is not part of the numbers above. Without a site there is none.

| What was open                               | Memory in Task Manager | Processor |
| ------------------------------------------- | ---------------------: | --------: |
| No site                                     |                   0 MB |        0% |
| `example.com`                               |                  70 MB |      0.1% |
| A page of the Python documentation          |                  90 MB |      0.1% |
| A project on GitHub                         |          145 to 165 MB |      0.1% |
| YouTube, the page that asks about cookies   |          285 to 310 MB | up to 1.5% |
| A video that plays                          |          240 to 255 MB |      1.4% |
| [Ferris Studio](panel/ferris-studio.md) with 3 pages, in an engine of its own |                  77 MB |      0.3% |
| The same with 12 pages                      |                  89 MB |      0.9% |
| The same, while one of the pages is used    |                 132 MB |      5.1% |

The same project on GitHub, when it is no longer on the screen:

| Out of sight for                            | Memory in Task Manager |
| ------------------------------------------- | ---------------------: |
| 3 seconds                                   |                 155 MB |
| 8 seconds                                   |                  70 MB |
| 35 seconds                                  |                   2 MB |
| 10 minutes, or as soon as its tab is closed |                   0 MB |

What stood still comes back at once, without loading again; after 10 minutes the page loads again. While it stands still, Windows moves what it
needs out of the way, compressed or on the disk.

All of this was measured on Windows. On Linux only one thing is known so far: without a graphics card the processor draws everything, which is a lot of
work, so turn on [Reduce motion](where-it-runs/linux.md#what-makes-it-better) there.

Measured on 23 December 2026, on the same computer, in a panel 500 points wide, 4 to 5 seconds for each row, two times; Ferris Studio once. The first page after a start takes one to two seconds to appear.

---

[All pages](../README.md) · Next: [Development](../developing/development.md)
