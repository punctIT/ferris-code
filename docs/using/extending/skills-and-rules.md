# Skills and rules

## Commands and skills

Type `/` at the start of a message to see everything you can start from there: commands of the app, such as `/rename`,
`/settings` or [`/team`](agents.md#they-work-as-a-team), and your own **skills**. Type `@` anywhere in a message to pick an agent.

A skill is a Markdown file with instructions, in a folder that has its name:

```markdown
---
description: Reviews my changes before a commit
argument-hint: "[file]"
---
Look at $ARGUMENTS.
Find bugs, unclear names and missing tests.
Start with the most important problem.
```

| Where                                | Who can use it                   |
| ------------------------------------ | -------------------------------- |
| `.agents/skills/review/SKILL.md`     | Everyone who works on the project |
| `~/.agents/skills/review/SKILL.md`   | You, in every project            |

Skills and commands made for Claude Code work too: `.claude/skills` and `.claude/commands` are read from the same two
places. When two have the same name, yours comes before the one in the project. The model also sees the names and
descriptions, and can open a skill by itself when it fits.

One skill comes with the app: `/studio`, for [Ferris Studio](../panel/ferris-studio.md). To change how it works, write your own skill with the name
`studio`; it takes its place.

| In the front matter              | What it does                                                          |
| -------------------------------- | --------------------------------------------------------------------- |
| `description`, `when_to_use`     | What the skill is for. Without them, the first words of the text       |
| `argument-hint`                  | What to write after the name                                          |
| `arguments`                      | Names for the arguments, to use as `$name`                            |
| `disable-model-invocation: true` | Only you can start it                                                 |
| `user-invocable: false`          | Only the model can open it                                            |

In the text, `$ARGUMENTS` is everything you wrote after the name, `$0`, `$1`… are its words, and
`${CLAUDE_SKILL_DIR}` is the folder of the skill. Other fields, such as `allowed-tools` or `model`, are ignored for
now, and a skill never runs commands by itself.

## Rules for a project

Write what the agent should always know about a project in `AGENTS.md`, or in `CLAUDE.md` if you already have one. It
is read again for every message.

| File                                         | When it is used                                          |
| -------------------------------------------- | -------------------------------------------------------- |
| `AGENTS.md`, else `CLAUDE.md`, else `.claude/CLAUDE.md` | Always                                       |
| `CLAUDE.local.md`                            | Always; keep it out of git                               |
| `.claude/rules/*.md`                         | Always, or only for the files named under `paths`        |
| `~/.agents/AGENTS.md`, else `~/.claude/CLAUDE.md` | In every project                                  |

A line can bring in another file of the project with `@docs/style.md`. Keep rules short: they take room from the
conversation, and on a small plan long ones are cut.

---

[All pages](../../README.md) · Next: [MCP servers](mcp-servers.md)
