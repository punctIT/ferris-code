# MCP servers

An MCP server gives the model more tools: the issues of a project, a database, a browser. **Settings → MCP servers**, or `/mcp`,
shows yours, with what each one can do, and **Add a server** takes either kind:

- **On this computer**: the command that starts it, such as `npx -y the-server`. What it needs to know, for example a token,
  goes under *variables*. You can also paste the JSON that the page of a server gives for other apps.
- **By link**: its address, such as `https://example.com/mcp`, and a key if it asks for one. A key is only sent over `https`, or
  to this computer.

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
on the right shows how each one is doing: connected, starting, waiting for your yes or failed, and then why. Click one to see
its tools, to try again or to turn it off.

> **A server on your computer runs with your rights**, like a command you approve. What it answers goes to the model, so use only
> servers you trust.

Not there yet: signing in with a browser (OAuth), the older `sse` links, and the prompts and files that some servers offer. They
work only in a session with a folder.

---

[All pages](README.md) · Next: [Your data](your-data.md)
