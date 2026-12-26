# MCP servers

An MCP server gives the model more tools: the issues of a project, a database, a browser. **Settings → MCP servers**, or `/mcp`,
shows yours, with what each one can do, and **Add a server** takes either kind:

- **On this computer**: the command that starts it, such as `npx -y the-server`. What it needs to know, for example a token,
  goes under *variables*. You can also paste the JSON that the page of a server gives for other apps.
- **By link**: its address, such as `https://example.com/mcp`, and a key if it asks for one. Many need no key, because you
  [sign in](#servers-you-sign-in-to). A key is only sent over `https`, or to this computer.

What you add there works in every project. A project can bring its own in a file named `.mcp.json`, the one Claude Code uses:

```json
{
  "mcpServers": {
    "issues": { "command": "npx", "args": ["-y", "the-server"], "env": { "TOKEN": "${ISSUES_TOKEN}" } },
    "docs": { "type": "http", "url": "https://example.com/mcp" }
  }
}
```

Such a server never starts before you say yes, once or always in that project, and when the project changes it you are asked
again. When two have the same name, the one of the project comes first.

You are asked before a tool is used, and can always allow that one in the project. In plan mode only the tools that say they
just look are there. Servers start with your first message and stop with the app, or after half an hour without work. The panel
on the right shows how each one is doing: connected, starting, waiting for your yes or for you to sign in, or failed, and then
why. Click one to see its tools, to try again or to turn it off.

What a tool does and what it needs has to be told to the model with every request. A few tools are told as they are. When a server brings many, the model only hears which servers there are and looks for the
tool it needs, so a large server doesn't make everything you ask more expensive.

## Servers you sign in to

Some servers want to know who you are, for example those of a service where you have an account. Then *sign in* shows up next to the
name. Open the server in **Settings → MCP servers** and press **Sign in**: its page opens in your own browser, you say yes there,
and the app goes on by itself. You have five minutes; **Stop waiting** gives up sooner.

You do this once. ferris-code never sees your password: it gets a pass from the site, keeps it in the credential store of your system
and changes it for a new one when it gets old. If a tool needs more rights than you gave, you are asked to sign in again.
**Sign out** forgets the pass, and tells the site to do the same if it can be told. Removing the server forgets it too.

This follows the standard of MCP, so a server has to let new apps introduce themselves. When one doesn't, the app says so, and you
can use a key from its site instead: write it in the *key* field of the server.

> **A server on your computer runs with your rights**, like a command you approve. What it answers goes to the model, so use only
> servers you trust.

Not there yet: the older `sse` links, and the prompts and files that some servers offer. Servers work only in a session with a
folder.

---

[All pages](../../README.md) · Next: [Themes](../themes.md)
