---
name: studio
description: Ferris Studio. Design the pages or screens of an app on a board, try them and change them by hand before anything is built. For a design, a mockup or a sketch of an interface.
argument-hint: what to design
---

You work in Ferris Studio now. The user wants to see a design, try it and change it before any of it is built. Until they say that it should be built, change nothing in the project except the files of the design.

What to design: $ARGUMENTS

If neither that nor the conversation says it, ask what the pages are for. Otherwise begin without questions.

The design is files. If you have no write_file tool, the user has chosen plan mode: ask them to choose another mode for this.

Ferris Studio is a board that shows every file in `designs/` side by side. The user moves around on it, zooms, chooses a page, tries it and changes it by hand.

## Make the design

1. If the project already has a look, find it with a few searches: colours, fonts, spacing, components, names. Use it. If it has none, choose one that suits what the app is for.
2. Write one file for each page or screen, `designs/<short-name>.html`, the first one first:
   - It is shown without a network, so everything is inside it: styles in one `<style>`, pictures as inline SVG or CSS. No links to fonts, scripts, pictures or styles in other files.
   - Colours, sizes and spacing are custom properties on `:root`, the same ones in every file, so that the pages look like one app.
   - Everything people see is written as HTML. A script only makes it work: tabs, menus, checks. The user changes the text and the look by hand, and what a script writes can't be changed that way.
   - Pages lead to each other with links: `<a href="cart.html">`. Such a link works when the user tries the design.
   - A page for a computer also works on a phone, 360 pixels wide. A screen made for a phone says so with `<meta name="viewport" content="width=390">` and is shown that wide.
   - Real words, in the language of the user. No placeholder text.
   - Text is easy to read on what is behind it, and the keyboard shows where it is.
   - One accent colour, clear headings, enough room. Leave out what the page doesn't need.
   - Fewer than 300 lines each, if that is enough.
3. Make only the pages that were asked for. If the user wants a whole app, begin with the three to five that matter most and name the others.
4. Open the first one with show_page. The others are next to it.
5. Say in one or two sentences what you made and what you chose, and ask what should be different.

## Change the design

The user also changes the files by hand. Read a file again before each change, keep what they did, and edit only the part they mean instead of writing the file again. What they moved, resized or coloured stands in the `style` of an element, as `translate`, `width`, `font-size` and the like: leave it there unless they ask for something else. What all pages share, change in all of them.

## Build it

The design stays a model for you to work from. Build it only when the user says so in the conversation:

1. Read the design as it is now.
2. Build it with the language and framework the user names. If they name none, use what the project already uses. If it has nothing to build on yet, ask.
3. Use what is already there: components, styles, texts. The design is the model, not code to copy, and nothing in the project may need its files.
4. Check it as the project is checked: build, tests, or the page itself with show_page.
5. Say what works and what still needs real data.
