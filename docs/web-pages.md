# Web pages

There are two ways to use the web here: you look at a site in the panel on the right, and the agent reads the text of a page.

## Sites in the panel

Open one with **+ → Web page** in the panel, with a click on a link in an answer, or ask the agent: *open the docs of this library
for me*, *show me the app on localhost:3000*. The conversation keeps a row for every page the agent opened, and a click on it brings the
page back.

It is a real browser, so videos, sign-ins and apps work. Above the page there are back, forward, load again, the
address, and a button that opens the page in your own browser. Write an address or some words: words are searched with DuckDuckGo.
Each session has one site, and the page follows the dark or light theme of the app when the site knows both.

**What it uses.** Nothing until you open a site. After that, as much as the site needs: a simple page about 70 MB, a video
site about 300 MB, sometimes more, [measured](performance.md#sites-in-the-panel). When you don't see the page, it gives memory back after 5
seconds, stands still after 30 and closes after 10 minutes; it loads again when you come back. A page that plays sound goes on. When you
close its tab, everything it used is gone.

**What sites may do.** They can't use your camera, microphone or location, send notifications, download files or start other
programs; for those, open the page in your own browser. The agent doesn't see what you do there, and it can't click or write in
a page.

This works on Windows for now, with the engine of Microsoft Edge, which Windows 11 already has.

## Pages the agent reads

Ask about something on the web and give its address, or let the agent open a page whose address it knows or found in your
project: documentation, a changelog, the guide of a library. It gets the text of the page, with its headings, lists, tables,
code and links, without menus, adverts and what is hidden. A long page comes in parts.

What a page says is only information for the agent. A page can still try to talk it into something, so read what it asks
you before you say yes.

Not there yet: searching the web, pages that show their text only in a browser, pages you have to sign in to, and PDF files. The
agent can open those for you in the panel, but it doesn't see them.

## When it asks

You are asked about every site the agent wants to open or read. *Always allow this site in this project* covers all the pages of
that site, not those of its other names: a yes to `python.org` is not a yes to `docs.python.org`. When a page sends the
agent on to another site, you are asked about that one too. Addresses on your computer or in your network, such as
`http://localhost:3000`, work as well, but that yes lasts only for the session.

Nobody asks about the sites you open yourself.

---

[All pages](README.md) · Next: [MCP servers](mcp-servers.md)
