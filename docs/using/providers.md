# Providers

A provider runs the model that thinks for the agent. You can connect several and choose a model from any of them.

## Connect a model

Open **Settings → Providers**. The tab *API keys* has those that need a key, or run on your own computer; *Subscriptions* is for
[the ChatGPT plan you already pay for](#with-your-chatgpt-plan). Under *API keys*, pick one:

- **Groq** has a free plan. Make a key at [console.groq.com/keys](https://console.groq.com/keys) and paste
  it there. The free plan allows about 8,000 tokens a minute; when they run out, the app waits and goes on
  by itself.
- **Claude** is paid by use; there is no free plan. Make a key at
  [platform.claude.com/settings/keys](https://platform.claude.com/settings/keys). Two things to know: the newest
  models need the standard 30-day data retention, and when one of them declines a request, Anthropic may answer
  with another Claude model instead.
- **OpenAI** gives you the models behind ChatGPT. Make a key at
  [platform.openai.com/api-keys](https://platform.openai.com/api-keys). It is paid by use, apart from a ChatGPT
  subscription. To use the subscription instead, [sign in](#with-your-chatgpt-plan).
- **Gemini** needs a key from [aistudio.google.com/apikey](https://aistudio.google.com/apikey). What it costs, and which
  models you may use without paying, depends on your Google project.
- **Mistral** makes its key at [console.mistral.ai/api-keys](https://console.mistral.ai/api-keys). What you may use without
  paying depends on your plan there.
- **DeepSeek** is paid in advance. Make a key at [platform.deepseek.com/api_keys](https://platform.deepseek.com/api_keys).
- **OpenRouter** gives you models of many makers with one key, from
  [openrouter.ai/settings/keys](https://openrouter.ai/settings/keys). Those with `:free` in their name cost nothing but have a small limit
  for each day. What you send goes through OpenRouter to whoever runs the model.
- **Ollama** and **Atomic Chat** run models on your own computer, without a limit. What you write stays in your
  network, as long as the model you pick runs there.

What you write in a conversation, and what the agent reads to answer it, is sent to the provider you chose.

The name of the model is under the text box; click it for the others. When there are many, write a part of the name you look for and
press Enter. Models that can't use tools are marked *only chats*: they can talk, but they can't work in a project. Some providers don't say which
ones those are, so the app learns it the first time such a model refuses.

## With your ChatGPT plan

If you have ChatGPT Go, Plus, Pro or Business, you can use it here without an API key:

1. Open **Settings → Providers → Subscriptions** and press **Continue with ChatGPT**.
2. Your browser opens the page of OpenAI. Sign in there and allow ferris-code to use your plan. ferris-code never sees your password.
3. Come back to the app. The models of your plan are in the list under the text box, in the group *chatgpt plan*.

The agent does everything it does with a key: it reads and changes files, runs commands and sends other agents. Good to know:

- What it uses counts toward the limits of your plan, the same ones as in ChatGPT, and an agent usually needs more than a chat. When the limit is reached, the
  answer stops with *Usage limit reached*, and **Manage usage** opens the page where OpenAI shows what is left. ferris-code can't see that.
- OpenAI calls this way of signing in a preview, so it may still change.
- Pictures can't be made with the plan; that needs an API key for one of [those that make them](#who-makes-pictures).
- **Sign out** takes the sign-in off this computer and asks OpenAI to end it too. The switch above it only hides the models.

There is nothing like it for Claude and Gemini: their subscriptions are for their own apps, so here they need an API key.

## A model on another computer

The model can also run on a stronger computer in the same network:

1. On that computer, start Atomic Chat, load a model, and set the host of its local API server to `0.0.0.0`, so other
   computers can connect. When Windows asks, allow it on private networks. For Ollama, set `OLLAMA_HOST=0.0.0.0`.
2. Find the address of that computer with `ipconfig`, on Linux `ip address`. It looks like `192.168.1.20`.
3. Here, open **Settings → Providers → Atomic Chat**, write that address and press **Connect**. The rest of the address,
   `http://` in front and `:1337/v1` at the end, is filled in for you.
4. If you set an API key there, write it here too.

What travels between the two computers isn't encrypted, so use this only in a network you trust. When the other computer is
off, ferris-code looks for it every 30 seconds and goes on when it is back. Pick a model that can use tools; without them it
can talk, but it can't read or change files. Some local models, such as Qwen2.5 Coder, write what they want to do as JSON in
the answer; ferris-code recognizes that and does it, after the same questions as always.

## A provider of your own

The one you use isn't in the list? Press **Add your own** in **Settings → Providers** and fill in what it gave you. No file has to be changed.

| Field          | What to write                                                                                                    |
| -------------- | ---------------------------------------------------------------------------------------------------------------- |
| **Name**       | How you want to see it in the app                                                                                |
| **Address**    | The address of its API, such as `https://ai.example.com/v1`. What is usual, like `https://` and `/v1`, is added when you leave it out |
| **Works like** | *OpenAI* for most providers and servers, *Claude* for those that take the requests of Anthropic                   |
| **API key**    | Only if it asks for one. It is kept in the credential store of your system, like all the others                   |
| **Models**     | Leave it empty and the app finds them. Write them, with a comma between, when the provider has no list or you want just a few |
| **Context**    | How many tokens its models can read, such as `128k`. Leave it empty if the provider says it by itself. The app shortens long conversations by this number |

**Add** saves it and tries it at once: you see how many models it has, or what is wrong. Its models are then in the list under the text box, and agents can use them
too. You can change all of it later, turn it off, or remove it together with its key.

A key is sent only over `https`, or over `http` to a computer in your own network.

## How much a model thinks

Some models can be told how hard to think. The bulb under the text box shows the levels of the one you use; [Thinking](using-the-agent.md#thinking) says what they mean.

| Provider       | Models with levels                                                                        |
| -------------- | ----------------------------------------------------------------------------------------- |
| **OpenAI**     | All that think. Older ones have low, medium and high, the newer ones also extra high and max |
| **Claude**     | Those that say so in Anthropic's own list, with the levels written there                   |
| **Groq**       | The GPT-OSS, Qwen 3.8 and Muse Spark models                                                |
| **Gemini**     | Those that think; the levels depend on the model                                           |
| **Mistral**    | Large, and the GLM models it hosts. Small and Medium only turn thinking on and off         |
| **DeepSeek**, **OpenRouter** | Those that say so in the list of the provider                                |
| **Ollama**, **Atomic Chat** | The GPT-OSS models. Others only turn it on and off                            |

A new model that the app doesn't know yet may have no levels until the app learns about it.

## Who shows the thoughts

- **Claude** and **OpenAI** send a summary of them. With a key, OpenAI does it only for organizations that are verified; for the others you see just the steps.
- **Groq**, **DeepSeek**, **Mistral** and most models of **OpenRouter** send them as they are.
- **Ollama** and **Atomic Chat** too, when the model thinks.
- **Gemini** keeps them to itself.

You pay for the thoughts of a model whether you see them or not, so the menu costs nothing more.

## Who makes pictures

| Provider       | Models that make pictures                                                                 |
| -------------- | ----------------------------------------------------------------------------------------- |
| **OpenAI**     | GPT Image. Your organization may have to be verified first                                 |
| **Gemini**     | Those with *image* or *banana* in their name                                               |
| **OpenRouter** | Those in its list of picture models, from several makers                                  |

The others only write. In the list of models they are marked *makes pictures*; [Pictures the model makes](using-the-agent.md#pictures-the-model-makes) says how to
use them. A picture is paid for like any other request, and usually costs more than an answer in words, so look at the price first.

## What it costs

**Settings → Usage**, or `/usage`, shows for each provider how many tokens and requests went into this session, today and
the last 7 days, and how much of your limits is left. The model you use comes first, and *Show more* opens the others. Click the name of a provider to fold its
card, or the eye to put it under *Show more* at the end of the page; the app remembers both.

The panel on the right has the short form for the model you chose: what is left of its limit, or the tokens of this session when the provider doesn't
say. Point at it for the rest, click it for the whole page.

A model remembers nothing between two requests, so each step of the agent sends the conversation again, and the number grows quickly. Most of it is remembered by the provider and
costs much less, often a tenth: point at the number to see how much. [What is sent](performance.md#what-is-sent-to-the-model) says what is in a request.

The app counts what providers report at the end of an answer, so
an answer you stop halfway may be missing, and so is anything you use outside ferris-code.

What is left comes from the provider too. Groq reports your requests for the day and your tokens for the minute, but not
the tokens left for the day. Claude and OpenAI report only limits for the minute, and the others, also the ChatGPT plan, none; your budget is in
your account, and the page has a link to it.

---

[All pages](../README.md) · Next: [Working with the agent](using-the-agent.md)
