# Web pages

The agent can search the web and read the text of a page. You can look at a site in the panel on the right, and let the agent see
and use it too.

![The agent opens the site it is building in the panel, orders something there like a guest, sees that the total is wrong, repairs it and orders again](../../images/films/panel/web-page.gif)

## Searching

Ask about something that isn't in your project, and the agent searches for it, then reads the pages it needs. It asks before it
searches and shows you the words, because they are sent to a search engine; you can always allow it in a project.

**Settings → Web search** says which one:

- **Exa** works right away, without a key, up to a limit. A key of your own raises it.
- **Tavily** and **Brave Search** need a key from their site; the page has a link to it.

There you can also turn searching off.

## Sites in the panel

Open one with **+ → Web page** in the panel, with a click on a link in an answer, or ask the agent: *open the docs of this library
for me*, *show me the app on localhost:3000*. The conversation keeps a row for every page the agent opened, and a click on it brings the
page back.

It is a real browser, so videos, sign-ins and apps work. Above the page there are back, forward, load again, the
address, and a button that opens the page in your own browser. Write an address or some words: words are searched with DuckDuckGo.
Each session has one site, and the page follows the dark or light theme of the app when the site knows both.

**What it uses.** Nothing until you open a site. After that, as much as the site needs: a simple page about 70 MB, a video
site about 300 MB, sometimes more, [measured](../performance.md#sites-in-the-panel). When you don't see the page, it gives memory back after 5
seconds, stands still after 30 and closes after 10 minutes; it loads again when you come back. A page that plays sound goes on. When you
close its tab, everything it used is gone.

**What sites may do.** They can't use your camera, microphone or location, send notifications, download files or start other
programs; for those, open the page in your own browser.

**What the agent sees.** Nothing, until you agree. Then it gets the text of the page from where you are on it, with a number on everything
that can be pressed or filled in. It asks for a picture only when the looks matter, as in *why is the button in the wrong place?*, because a
picture costs many more tokens than the text. That includes what only you can see because you are signed in, so think about it before you
say yes. A yes is for once, or for that site until the session ends.

**What the agent can do there.** Ask *play the second video* or *look for shoes under 200 lei*, and it presses, writes and scrolls on the page
while you watch. It asks first and says what it wants to press or write; you can say yes once, or for that site until the session ends. For the
site it is as if you did it yourself, also when it sends, buys or deletes something. When a press leads to another site, you are asked again
before the agent sees it. It never writes in fields for passwords, card numbers or codes: fill those in yourself and tell it to go on. In plan
mode it only looks and scrolls.

On Windows this works with the engine of Microsoft Edge, which Windows 11 already has. On Linux it is WebKitGTK, which
[you may have to install](../where-it-runs/linux.md#what-makes-it-better).

## Pages the agent reads

Ask about something on the web and give its address, or let the agent open a page whose address it knows or found in your
project: documentation, a changelog, the guide of a library. It gets the text of the page, with its headings, lists, tables,
code and links, without menus, adverts and what is hidden. A long page comes in parts.

What a page says is only information for the agent. A page can still try to talk it into something, so read what it asks
you before you say yes.

It can't read PDF files, pages that show their text only in a browser, or pages you have to sign in to. The last two it can open
for you in the panel and, if you agree, look at them there.

## When it asks

You are asked about every site the agent wants to open or read. *Always allow this site in this project* covers all the pages of
that site, not those of its other names: a yes to `python.org` is not a yes to `docs.python.org`. When a page sends the
agent on to another site, you are asked about that one too. Addresses on your computer or in your network, such as
`http://localhost:3000`, work as well, but that yes lasts only for the session.

Nobody asks about the sites you open yourself.

---

[All pages](../../README.md) · Next: [Agents](../extending/agents.md)
