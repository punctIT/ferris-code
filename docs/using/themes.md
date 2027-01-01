# Themes

Make ferris-code look the way you like, in **Settings → Appearance**.

![The accent colour turns violet and teal, soft lights replace the beach, then a theme of one's own is added: a night with a moon behind the new session, and a grey cat that thinks and works instead of Ferris](../images/films/app/own-theme.gif)

## Choose a look

Click a theme and the whole app changes: colours, background, fonts and mascot. Six come with the app: *Ferris*, *Deep sea*, *Forest*, *Berry*, *Graphite* and *Paper*.

Three are shown at a time. Turn the wheel over them, drag them or use the arrows to see the next ones, or press **Show all** for all of them at once.

Under them you can change one thing at a time. Fonts and sizes stay that way with every theme. Accent, background and mascot are those of the theme again when you choose another one, and yours stay in the list:

| Setting               | What you can choose                                                        |
| --------------------- | -------------------------------------------------------------------------- |
| Light or dark         | One of them, or whichever your computer uses                                |
| Accent colour         | One of seven, or any other                                                 |
| Text and code font    | Any font installed on your computer                                        |
| Text and code size    | Larger or smaller, apart from each other                                   |
| Interface size        | Everything at once, also with `Ctrl` `+` and `Ctrl` `-`                    |
| Background            | A GIF or picture of yours, the beach, soft lights or nothing               |
| Mascot                | Your own, from a GIF or a folder of GIFs, the one of the theme, or Ferris  |

## Your own background and mascot

You don't need a theme for either:

- **Background → A GIF or picture…** puts yours behind every new session.
- **Mascot → A GIF…** gives you a mascot that always plays the same animation.
- **Mascot → A folder of GIFs…** gives you one with an animation for each thing it does. Name the files after what they show: `idle.gif`, `thinking.gif`, `working.gif`, `waiting.gif`, `done.gif`,
  `sleeping.gif`, `walking.gif`, `held.gif`, `offline.gif`, `announcing.gif`. Only the first one is needed.

Your mascot does all that Ferris does, also on the desktop. The files stay where they are, so don't delete them. To keep everything together, press **Make my own**: what you chose is copied into a theme.

## Add a theme

A theme is a folder with everything in it: colours, background, mascot and fonts. When you have one, press **Add a theme…** and choose it. The app keeps a copy, so you may move or delete the folder you chose.
**Open folder** shows where the copies are. A folder you put there yourself appears too.

The two buttons on a theme of yours open its folder and remove it. You are asked before it is removed.

## Make your own

1. Choose the theme that is closest to what you want and press **Make my own**. You get a folder with a place for everything, and it opens.
2. Put your files where they belong: a GIF in `background/`, the animations of a mascot in `mascot/idle/`, `mascot/working/` and so on, fonts in `fonts/`. The app shows them when you come back to it.
3. For the colours and the name, open `theme.toml` in any text editor, change them and save.

```text
my-ferris/
├── theme.toml
├── background/
├── mascot/
│   ├── idle/
│   ├── thinking/
│   ├── working/
│   └── …
├── fonts/
└── README.md
```

The `README.md` in that folder explains all of it. You can also [read it here](../../assets/themes/guide.md). If the app can't understand something, it says which file or line it is,
and the look you had stays.

You can ask the agent too: open the folder of the theme as a project and tell it what you want.

## Good to know

- The same folder works on Windows and on Linux. To give your theme to somebody, send them the folder.
- A theme holds only pictures, fonts and texts. It can't run anything.
- A GIF is played only while you see it. **Reduce motion** stops the background and the mascot.
- Light and dark can't be chosen for a theme that has only one of them.

---

[All pages](../README.md) · Next: [Your data](your-data.md)
