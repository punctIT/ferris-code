# Agents

## Helper agents

To look through many files, or for a piece of work that stands on its own, the agent can send another one,
which has its own conversation and comes back with a report. That keeps the main conversation short. An *Explore* agent only
reads; a *General* one can also change files and run commands, and asks you just like the main agent does. It can send as many as
you ask for. The panel on the right shows five at a time, those at work first: scroll there for the others, or press
*Show all* for a larger list. Click an agent to see its conversation next to yours: what it read, what it wrote and which
commands it ran. Drag the edge to make it wider, or very narrow to close it. You can stop each one on its own.

Type `@` in a message to ask for one yourself. You can also [write your own](#write-your-own), for a kind of work you need often.

They use the model of the conversation unless you pick others in **Settings → Agents**, one for each kind. That model
can be from another provider: Claude can lead while Gemini or a local model does the searching. How many work at the same time
depends on the limit of that provider: one at a time on a free plan, or when it doesn't say what the limit is, and up to four
on a large one. Only one of them changes files at any moment.

You can also say it in the message: "send an agent on Groq to look for the tests" or "ask Gemini to review this". The main agent
knows which models you have connected and starts the one you named, whatever the settings say. The name of a provider is enough:
then it takes the usual model of that provider. When several models fit, or none, no agent starts with another model behind your back.

## Write your own

An agent is a Markdown file too: what it is for at the top, then how it should work.

```markdown
---
description: Reviews a change and reports what is wrong
tools: Read, Grep, Glob
model: opus
---
Read the files that changed and the code that uses them.
Look for bugs first, then for missing tests.
Report each problem with the file and the line.
```

| Where                            | Who can use it                    |
| -------------------------------- | --------------------------------- |
| `.agents/agents/reviewer.md`     | Everyone who works on the project |
| `~/.agents/agents/reviewer.md`   | You, in every project             |

The part at the top is optional: a plain Markdown file is an agent too, with all the tools, and its first sentence says what it is for. Only an empty
file and `README.md` are left out. The file has to be in one of the folders above, `.agents/agents` with the dot; you can also ask the agent to
write one for you.

Agents made for Claude Code work too: `.claude/agents` is read from the same two places, with the folders inside. When two
have the same name, the one of the project comes first. The main agent sees the names and descriptions and sends one when it
fits. To ask for one yourself, type `@` in a message, pick it from the list and write what it should do, for example
`@reviewer look at src/login.py, then ask @explore who uses it`. The built-in ones are in the list too, and in plan mode only
those that look. **Settings → Agents** shows them all, with what each can do, and there you can give one another model.

| In the front matter          | What it does                                                                     |
| ---------------------------- | -------------------------------------------------------------------------------- |
| `description`                | What the agent is for. Without it, the first sentence of the file                |
| `name`                       | Its name. Without it, the name of the file                                       |
| `tools`                      | The only tools it gets: `Read`, `Grep`, `Glob`, `WebFetch`, `Edit`, `Write`, `Bash`. Without it, all of them |
| `disallowedTools`            | Tools it doesn't get                                                             |
| `model`                      | A model you have connected, such as `opus` or `gpt-oss-120b`. Without it, or with `inherit`, the one of the conversation |
| `effort`                     | How hard it thinks: `minimal`, `low`, `medium`, `high`, `xhigh` or `max`. A level its model doesn't have becomes the closest one. Without it, the effort of the conversation |
| `permissionMode: plan`       | It only looks                                                                    |

To keep an agent to some tools of an [MCP server](mcp-servers.md), write `mcp__github` for the whole server or
`mcp__github__search_issues` for one tool.

A file can take tools away from an agent, never give it more rights: it asks you before edits and commands like every other
agent, and in plan mode it only looks. When the file names a Claude model and Claude isn't connected, the agent uses the model
of the conversation. Any other model that can't be used stops the agent, and the main one tells you. Other fields, such as
`skills`, `hooks`, `mcpServers` or `maxTurns`, are ignored for now, and so are tools that ferris-code doesn't have.

---

[All pages](../../README.md) · Next: [Skills and rules](skills-and-rules.md)
