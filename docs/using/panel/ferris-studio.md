# Ferris Studio

See your app before it is built. You say what you want and the agent draws its pages. They lie next to each other on a board, where you
can move around, look closer and change them. They stay in your project, for the agent to build from when you ask it to.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="../../images/studio-light.png">
  <img alt="Ferris Studio: three pages of a weather app on a board, with the title of one of them chosen and its text, colours and size below" src="../../images/studio-dark.png">
</picture>

## Start

1. Click **Ferris Studio** in the sidebar and choose the folder of your project.
2. Write what you want: `/studio a weather app with a page for today, one for the week and one for alerts`.
3. The agent makes the pages and shows them on the board, in the panel on the right.

In a session that is already open, ask for a design in your own words, write `/studio …`, or use **+ → New design…** in the panel.
**+ → Ferris Studio** opens the board again.

## Move around

| To                      | Do this                                                                                  |
| ----------------------- | ---------------------------------------------------------------------------------------- |
| Look closer or farther  | Turn the mouse wheel, pinch, or press `+` and `-`                                        |
| Move the board          | Drag it, move two fingers on a touchpad, or use the arrows                               |
| Go to a page            | Double-click it                                                                          |
| See all pages           | Double-click an empty place, press `0`, or use the button at the end of the bar below   |
| Put a page elsewhere    | Drag it by its name                                                                      |
| See the board bigger    | Press the two arrows at the top of the panel, and `Esc` to go back                       |

A click on a page chooses it. The buttons above and below the board are about that page.

## Change it

**Say it.** Write what should be different, as in any conversation: *make it calmer*, *add a page with the last orders*.

**Do it yourself.** Press the pencil above the board and click a part of a page. Below the board you can change its text, colours, size, weight,
sides, the space inside and the corners. The buttons next to its name choose the part around it, move it, copy it or delete it, and the arrow above
the board takes your last change back. Everything is saved right away, in the same file the agent works on, so it keeps what you did.

**Point at it.** With a part chosen, the speech bubble starts a message about it, so you don't have to describe where it is.

## Try it

On the board the pages stand still. Press the triangle to use the one you chose: buttons, tabs and menus do what they would do in the app, and
a link to another page takes you there. The three screens below the board show a page as on a computer, a tablet and a phone.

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

Pages are shown on Windows for now, with the engine of Microsoft Edge. Elsewhere you get the files and can open them in a browser.

---

[All pages](../../README.md) · Next: [Web pages](web-pages.md)
