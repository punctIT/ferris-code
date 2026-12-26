# A theme for ferris-code

A theme is a folder. Put your files in it and the app uses them: a GIF for the background, the animations of your own mascot, fonts. The same folder works on Windows and on Linux.

```text
night-garden/
├── theme.toml              name, colours and sizes
├── background/
│   └── garden.gif          behind a new session
├── mascot/
│   ├── idle/
│   │   ├── sit.gif         several files take turns
│   │   └── yawn.gif
│   ├── working/
│   │   └── type.gif
│   └── walking/
│       └── walk.gif
└── fonts/
    ├── text/
    │   └── Nunito.ttf
    └── code/
        └── JetBrainsMono.ttf
```

**Make my own** in **Settings → Appearance** makes such a folder with everything in its place and opens it. While the theme is in use, a file you put there
shows as soon as you come back to the app. Empty folders change nothing, so fill only the ones you want.

It can be as small as you like: a folder with only a `background.gif` or a `mascot.gif` in it is already a theme.

## `background/`

Put a GIF or a picture here. It fills the window behind a new session. If there are several, the first one by name is used.

A file called `light`, such as `light.gif`, is for the light side.

A GIF of about 1280 × 720 with less than 10 seconds looks good and stays light. Words are easier to read over a calm picture; `dim` and `blur` in `theme.toml` help too.

## `mascot/`

Your own mascot takes the place of Ferris: next to the title, while the agent works, in the notices and on the desktop. Each thing it does has a folder:

| Folder        | When                                                 | While it is empty |
| ------------- | ---------------------------------------------------- | ----------------- |
| `idle/`       | Nothing happens. Begin with this one                 |                   |
| `thinking/`   | The model thinks                                     | `idle`            |
| `working/`    | The agent works                                      | `thinking`        |
| `waiting/`    | The agent waits, for you or for a limit              | `idle`            |
| `done/`       | The answer is ready                                  | `idle`            |
| `sleeping/`   | It takes a nap                                       | `idle`            |
| `walking/`    | It walks along your desktop, drawn going right       | `idle`            |
| `held/`       | You carry it with the mouse                          | `idle`            |
| `offline/`    | There is no connection                               | `sleeping`        |
| `announcing/` | It tells you something from the desktop              | `done`            |

- Up to 8 files in a folder take turns.
- Instead of a folder, a file with the same name works as well: `mascot/idle.gif`, `mascot/idle-2.gif`.
- One GIF alone in `mascot/`, with any name, is used for everything.
- Use GIF, WebP or PNG files with a transparent background. About 256 pixels high is enough.
- Let the feet touch the bottom edge of the picture. Files of the same size keep the mascot in its place when it changes what it does.

The same kind of folder can be chosen without a theme: **Settings → Appearance → Mascot → A folder of GIFs…**

## `fonts/`

`fonts/text/` is for all text, `fonts/strong/` for bold text and `fonts/code/` for code and commands, whose letters should have the same width. Each takes one `.ttf` or `.otf` file.
Without a bold one, the font of the text is used.

## `theme.toml`

Here you write the rest. Everything in it can be left out, and then stays as it usually is.

```toml
name = "Night garden"
author = "Ana"

[dark]
bg = "#101418"
text = "#E6EAED"
accent = "#8BC34A"

[light]
bg = "#F7F9F4"
text = "#1C2419"
accent = "#4E7F1F"

[background]
dim = 25

[text]
size = 105

[mascot]
name = "Miso"
```

Without a `name`, the theme is called like its folder.

### `[dark]` and `[light]`

Write both, and the theme follows the choice between light and dark. Write one, and the theme always looks that way.

Three colours are enough: `bg`, `text` and `accent`. The others are worked out from them, and made easy to read. To choose one of them yourself, add it:

| For                  | Names                                                                                 |
| -------------------- | ------------------------------------------------------------------------------------- |
| What lies behind     | `sidebar` `surface` `selected` `segment_on` `code_bg` `preview_bg` `tasks_bg`         |
| Lines                | `divider` `border` `input_border`                                                     |
| Words                | `strong` `text_row` `secondary` `note` `muted` `disabled` `code_text`                 |
| The accent           | `accent_text` `accent_hover` `on_accent` `inline_code`                                |
| Added                | `green` `green_badge` `diff_add_bg` `diff_add_text` `diff_add_gutter`                 |
| Removed, or failed   | `red` `diff_del_bg` `diff_del_text` `diff_del_gutter`                                 |
| Colours of code      | `blue` `yellow` `number` `function`                                                   |
| Ferris               | `ferris`                                                                              |

A colour is written as `#1E88E5` or `#18E`.

### `[background]`

| Name    | What it means                                                                                         |
| ------- | ----------------------------------------------------------------------------------------------------- |
| `dim`   | How much of the background colour lies over the picture, from 0 to 95. Without it, 25                 |
| `blur`  | How soft the picture is, from 0 to 40                                                                 |
| `scene` | What to show while there is no picture: `beach`, `lights` or `none`                                   |

### `[text]`

`size` is the size of the text in percent and `code_size` that of the code, both from 80 to 150. What you choose in Settings goes before what the theme says.

### `[mascot]`

`name` is what the app calls it, up to 24 letters. The edges of pixel art, up to 64 pixels wide and high, stay sharp by themselves; `pixelated = true` or `false` decides it for larger or smaller files.

### Files in other places

If you would rather arrange the files your way, name them. What is named here goes before what lies in the folders above.

```toml
[background]
picture = "art/garden.gif"
light_picture = "art/morning.gif"

[text]
font = "art/Nunito.ttf"
strong_font = "art/Nunito-Bold.ttf"
code_font = "art/JetBrainsMono.ttf"

[mascot]
idle = ["cat/sit.gif", "cat/yawn.gif"]
working = "cat/type.gif"
```

Files are named with `/`, also on Windows. They have to be inside the folder of the theme.

## Good to know

- If something can't be used, **Settings → Appearance** says which file or line it is, and the look you had stays.
- Pictures may be PNG, JPEG, WebP, GIF or BMP, at most 8192 pixels wide and high. A video has to be saved as a GIF or an animated WebP first.
- When a theme is added, only its pictures, fonts and texts (`.toml`, `.md`, `.txt`) are copied, up to 200 files and 256 MB. A theme can't run anything.
- To give your theme to somebody, send them the folder. Mind whose pictures and fonts you put in it.
