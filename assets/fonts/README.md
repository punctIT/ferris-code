# Fonts

The app looks here for the fonts of its design, IBM Plex, which has the SIL OFL 1.1 license:

| File                      | What it is for                           |
| ------------------------- | ---------------------------------------- |
| `IBMPlexSans-Regular.ttf` | Text                                     |
| `IBMPlexSans-Medium.ttf`  | Titles and buttons                       |
| `IBMPlexMono-Regular.ttf` | Code, paths, keys, commands and changes  |

They are optional. Without them the app uses the fonts of the system, such as Segoe UI and Cascadia on Windows, then those that come with egui. When it starts from a
terminal, it says there which font it didn't find. Only an app you build yourself looks here; in the others, choose fonts under **Settings → Appearance**.
