# Agents

## Helper agents

To look through many files, or for a piece of work that stands on its own, the agent can send another one,
which has its own conversation and comes back with a report. That keeps the main conversation short. An *Explore* agent only
reads; a *General* one can also change files and run commands, and asks you just like the main agent does. It can send as many as
you ask for. The panel on the right shows five at a time, those at work first: scroll there for the others, or press
*Show all* for a larger list. Click an agent to see its conversation next to yours: what it read, what it wrote and which
commands it ran. Drag the edge to make it wider, or very narrow to close it. You can stop each one on its own.

Type `@` in a message to ask for one yourself. You can also [write your own](#write-your-own), for a kind of work you need often.

They use [the model of the conversation](#which-models-they-may-use), unless you allow others. They all work at the
same time, next to the main agent, which can start another one while the first is still busy. Each one gets files of its own to change, and
what it reports reaches the main agent as soon as it is ready.

**How many at once** depends on the memory that is free when the conversation starts: one agent for every 128 MB, at least 8 and at most 64. The others wait for a seat. On a free
plan they share a small limit, so many agents aren't faster there: after the first "too many requests" they ask one by one.

Plain words are enough: "start two agents, one writes the code and one tests it". When a message asks for agents, the app reminds the model that only its own
tool starts them. A file about agents that it wants to write before any of them is at work is sent back once, without asking you, because models sometimes write a script that plays the
agents instead of starting them.

## Which models they may use

What an agent reads is sent to the provider of its model. So that private code doesn't end up with a provider you didn't
choose for it, agents stay on the model of their conversation. **Settings → Agents → Models agents may use** changes that, for all projects:

| Choice            | What agents run on                                                                                  |
| ----------------- | --------------------------------------------------------------------------------------------------- |
| **Same model**    | Only the model of the conversation. This is how it starts                                           |
| **Same provider** | Also the other models of that provider, such as a quicker one for searching                         |
| **Any model**     | Every model you have connected: Claude can lead while Gemini or a local model does the searching    |

The choice stands above everything else: the model picked for a kind of agent in Settings, the one in the file of an agent, and the
one that a message or the main agent asks for. A model from Settings or from a file that isn't allowed is left out, and the agent
runs on the model of the conversation. When a message names one that isn't allowed, no agent starts for it, and the main agent tells you why.

The choice counts for each agent that starts or goes on after you make it. One that is already at work finishes on the model it has;
stop it if you don't want that.

When others are allowed, pick one for each kind of agent on the same page, or name it in a message: "send an agent on Groq to look for the
tests" or "ask Gemini to review this". The name of a provider is enough: then it takes the usual model of that provider. When several
models fit, or none, no agent starts with another model behind your back.

## A shared list of tasks

For work with many pieces, the main agent writes a list, and the agents take the next task by themselves until none is left. Ask for it in plain words:
"make a list with everything that has to be done and let 6 agents work on it".

![Four agents build a small site: the shared list fills with ticks, one of them is told to show both °C and °F, and one finds a mistake that another repairs](../../images/films/agent/team.gif)

- A task can wait for others: the tests start after the code they test, and get what came out of it.
- A task can be for one certain agent, by name.
- What an agent can't finish goes to another one. If two of them give up on it, the task is marked as failed, and the main agent hears why.
- The list is saved with the conversation. After a stop or a restart, say "go on with the list".

You can say how many agents you want. If you don't, there are as many as there are tasks, up to 8. `/team` shows the list, who works on what, and what came out of each task.

## Talk to one

Click an agent, and there is a box under its conversation. What you write there goes only to that agent:

- **While it works**, it reads your message before its next step, and nothing it does is stopped. Until then the message waits above
  the box, where you can edit it, take it away or press *Send now*, which doesn't wait for a long command either.
- **When it is done**, it goes on from where it was, with all it already knows. The main agent finds the new report with your next message.

`Esc` in that box only takes you out of it. To stop the agent, press the red square at the top.

## They work as a team

Agents of the same conversation can write to each other. One writes the code, another one checks it; when the second finds a mistake it tells the
first, which reads that before its next step and repairs it. If the first was already done, it goes on from where it was. The main agent
can write to them too, instead of sending a new one that has to read everything again.

Every agent knows from the start who works next to it, so it writes to the others directly and doesn't leave notes in files. When one asks another
something, the answer always comes back: if the one asked forgets to write, its last words are sent. They don't have to start together: what is written to
an agent that isn't there yet waits for it.

Type `/team` to follow it: a tab opens on the right with the [shared list](#a-shared-list-of-tasks), if there is one, and with who wrote to whom, and what. It starts with **All**: everything
the agents, the main agent and you wrote. Pick a name there to see only what that one wrote or got. Click a task to read all of it and what came out, or a name to see that agent. The same
messages are in the conversations of the agents, at the place where they were read.

It is a chat for you too. Write in the box at the bottom, and choose right above it who reads it: everyone at work, the main agent, or one of them. The
helpers answer in the same place, the main agent in the conversation itself. When nobody is at work, your message goes to the main agent.

- Each conversation has its own team. Its agents never see, and never reach, those of another one.
- It costs little: a message goes along with the next step of the one it is for, so nothing is asked just to read it. They write only what changes
  the work of the other, and there is a limit to how often, so they can't go on talking for ever.
- An agent you stopped stays stopped until you or the main agent write to it.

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
those that look. **Settings → Agents** shows them all, with what each can do, and there you can give one another model, when [you allow it](#which-models-they-may-use).

| In the front matter          | What it does                                                                     |
| ---------------------------- | -------------------------------------------------------------------------------- |
| `description`                | What the agent is for. Without it, the first sentence of the file                |
| `name`                       | Its name. Without it, the name of the file                                       |
| `tools`                      | The only tools it gets: `Read`, `Grep`, `Glob`, `WebFetch`, `Edit`, `Write`, `Bash`. Without it, all of them |
| `disallowedTools`            | Tools it doesn't get                                                             |
| `model`                      | A model you have connected, such as `opus` or `gpt-oss-120b`, when [you allow others](#which-models-they-may-use). Without it, or with `inherit`, the one of the conversation |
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
