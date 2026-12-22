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
of them long, and does more than this app; rust-code had one short session.

Measured once, on 22 December 2026: release build of version 0.1.0, Windows 11, Ryzen 7 7435HS, 24 GB of RAM, GeForce RTX
4050 Laptop, with `qwen2.5-coder-14b-instruct` (Q5_K_M) in Atomic Chat.

---

[All pages](README.md) · Next: [Development](development.md)
