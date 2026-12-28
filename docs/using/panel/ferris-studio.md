# Ferris Studio

See your app before it is built. You say what you want and the agent draws its pages. They lie next to each other on a board, where you
can move around, look closer and change them. They stay in your project, for the agent to build from when you ask it to.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="../../images/studio-light.png">
  <img alt="Ferris Studio: three pages of a weather app on a board, with the title of one of them chosen, its handles around it and its colours and size above" src="../../images/studio-dark.png">
</picture>

## Start

1. Click **Ferris Studio** in the sidebar and choose the folder of your project.
2. Write what you want: `/studio a weather app with a page for today, one for the week and one for alerts`.
3. The agent makes the pages and shows them on the board, in the panel on the right.

In a session that is already open, ask for a design in your own words, write `/studio …`, or use **+ → New design…** in the panel.
**+ → Ferris Studio** opens the board again.

## Move around

| To                      | Do this                                                                                          |
| ----------------------- | ------------------------------------------------------------------------------------------------ |
| Look closer or farther  | Turn the mouse wheel, pinch, or press `+` and `-`                                                |
| Move the board          | Drag an empty place, drag with the middle button or with `Space` held, or use two fingers on a touchpad |
| Put a page elsewhere    | Drag it. A page you are looking at closely is dragged by its name                                |
| Go to a page            | Double-click its name                                                                            |
| See all pages           | Double-click an empty place, or press `0`                                                        |
| See the board bigger    | Press the two arrows at the top of the panel, and `Esc` to go back                               |

## Change it

**Say it.** Write what should be different, as in any conversation: *make it calmer*, *add a page with the last orders*.

![Three pages of a weather app on a board: a page is moved, a title is dragged, written again and pulled larger, a text gets a colour from the menu of the right click, then the agent turns every page from blue to orange](../../images/films/panel/ferris-studio.gif)

**Do it yourself.** Click a page, then anything on it:

| To                      | Do this                                                                                          |
| ----------------------- | ------------------------------------------------------------------------------------------------ |
| Move it                 | Drag it anywhere, also over something else. It snaps to what is near; hold `Ctrl` to be free of that, or `Shift` to go straight |
| Make it larger          | Drag a corner or a side. A corner of a text makes its letters larger                             |
| Write                   | Double-click a text and type. `Esc`, or a click beside it, ends the writing                      |
| Change colours and more | Use the small bar above it, or **right-click** it                                                |
| Add something           | Press the text or the box in the tools, then click where it should be, or right-click the page  |
| Reach what is around it | Right-click and choose *Choose what is around it*, or `Ctrl`-click                               |

Everything is saved right away, in the same file the agent works on, so it keeps what you did.

**Point at it.** The speech bubble starts a message about the part you chose, so you don't have to describe where it is.

### Auto-adjust

With **auto-adjust** off, as it is at first, everything stays exactly where you put it. Nothing else moves, even when you delete a part or put one text over another.

With it on, the page makes room: a part you drag goes between the others, and they move along as they would in an app. The button is in the tools, and in the menu of a right click.

### Keys

| Keys                                   | What they do                                     |
| -------------------------------------- | ------------------------------------------------ |
| Arrows, with `Shift` for longer steps  | Move what you chose                              |
| `Enter`                                | Write in it                                      |
| `Delete`                               | Delete it                                        |
| `Ctrl` `D`                             | Copy it                                          |
| `Ctrl` `Z`, `Ctrl` `Shift` `Z`         | Take the last change back, do it again           |
| `]` and `[`                            | To the front, to the back                        |
| `Esc`                                  | Choose nothing                                   |

## The tools

The bar with the tools stands where you want it: drag it by its dots to another side of the board, or click the dots and choose one. *Hide the tools* leaves only a small
button that brings them back. The app remembers what you chose.

## Try it

On the board the pages stand still. Press the triangle to use the one you chose: buttons, tabs and menus do what they would do in the app, and
a link to another page takes you there. The three screens in the tools show a page as on a computer, a tablet and a phone.

## Have it built

A design is something the agent can look at, not a part of your app. When you like it, say so in the conversation, and in what it should be
made: *build these pages in React*, *make the window from the home page in Qt*. Nothing is built before you ask.

## Good to know

- Each page is one file, `designs/<name>.html`. Keep it in git, open it in any browser, or delete it. Where the pages lie is in `designs/board.json`.
- What a script of a page draws can't be changed by hand. Ask the agent.
- When you and the agent change a page in the same moment, the agent's version stays.
- **Undo** under an answer leaves a page alone when you changed it after that answer.
- A design has no way out: it can't load anything from the internet or send anything there. That is why pictures and fonts are inside it.
- The board shows 60 pages at most. It uses about 80 to 90 MB while you see it, [measured](../performance.md#sites-in-the-panel), more while you
  use a page, and gives that back as [a site](web-pages.md#sites-in-the-panel) does.

Pages are shown with the engine of Microsoft Edge, on Linux with WebKitGTK. They are plain files too, so any browser opens them.

---

[All pages](../../README.md) · Next: [Web pages](web-pages.md)
