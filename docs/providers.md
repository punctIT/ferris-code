# Providers

A provider runs the model that thinks for the agent. You can connect several and choose a model from any of them.

## Connect a model

Open **Settings → Providers** and pick one:

- **Groq** has a free plan. Make a key at [console.groq.com/keys](https://console.groq.com/keys) and paste
  it there. The free plan allows about 8,000 tokens a minute; when they run out, the app waits and goes on
  by itself.
- **Claude** is paid by use; there is no free plan. Make a key at
  [platform.claude.com/settings/keys](https://platform.claude.com/settings/keys). Two things to know: the newest
  models need the standard 30-day data retention, and when one of them declines a request, Anthropic may answer
  with another Claude model instead.
- **OpenAI** gives you the models behind ChatGPT. Make a key at
  [platform.openai.com/api-keys](https://platform.openai.com/api-keys). It is paid by use, and a ChatGPT subscription
  doesn't include it: the two are billed apart.
- **Gemini** needs a key from [aistudio.google.com/apikey](https://aistudio.google.com/apikey). What it costs, and which
  models you may use without paying, depends on your Google project.
- **Ollama** and **Atomic Chat** run models on your own computer, without a limit. What you write stays in your
  network, as long as the model you pick runs there.

What you write in a conversation, and what the agent reads to answer it, is sent to the provider you chose.

## A model on another computer

The model can also run on a stronger computer in the same network:

1. On that computer, start Atomic Chat, load a model, and set the host of its local API server to `0.0.0.0`, so other
   computers can connect. When Windows asks, allow it on private networks. For Ollama, set `OLLAMA_HOST=0.0.0.0`.
2. Find the address of that computer with `ipconfig`. It looks like `192.168.1.20`.
3. Here, open **Settings → Providers → Atomic Chat**, write that address and press **Connect**. The rest of the address,
   `http://` in front and `:1337/v1` at the end, is filled in for you.
4. If you set an API key there, write it here too.

What travels between the two computers isn't encrypted, so use this only in a network you trust. When the other computer is
off, rust-code looks for it every 30 seconds and goes on when it is back. Pick a model that can use tools; without them it
can talk, but it can't read or change files. Some local models, such as Qwen2.5 Coder, write what they want to do as JSON in
the answer; rust-code recognizes that and does it, after the same questions as always.

## What it costs

**Settings → Usage**, or `/usage`, shows for each provider how many tokens and requests went into this session, today and
the last 7 days, and how much of your limits is left. The app counts what providers report at the end of an answer, so
an answer you stop halfway may be missing, and so is anything you use outside rust-code.

What is left comes from the provider too. Groq reports your requests for the day and your tokens for the minute, but not
the tokens left for the day. Claude and OpenAI report only limits for the minute, and Gemini reports none; your budget is in
your account, and the page has a link to it.

---

[All pages](README.md) · Next: [Working with the agent](using-the-agent.md)
