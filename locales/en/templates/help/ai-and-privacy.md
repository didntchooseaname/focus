# AI and privacy

The assistant reads the notes you show it, searches in the vault and proposes changes. It is off until you choose where it runs. Back to [[index|Help]].

## Where it runs

- On your machine: Ollama, LM Studio, vLLM or a server that speaks like OpenAI. Nothing leaves it.
- At a provider: DeepSeek, OpenCode, OpenAI or Anthropic, with your key. The key is kept in the keyring of your desktop, or read from a variable such as `DEEPSEEK_API_KEY`. It is never in the settings nor in a message.

## What is sent

Nothing goes out by itself. A question goes with what you see in the list above its box: the note that shows, what is selected in it, the notes that you added with `@`. Take out what should stay. When the model searches or reads a note to answer, this shows in the conversation and what it read goes too.

```mermaid
flowchart LR
  A[Question and notes] --> B[Secrets hidden]
  B --> C[Model]
  C --> D[Answer]
  D --> E[Secrets put back here]
```

Before sending, passwords, hashes, keys and tokens are replaced by marks such as `SECRET_1`, and put back in the answer on your machine. The settings can hide addresses and names of machines too.

> [!warning] Hiding works on patterns
> A secret that looks like ordinary words is sent as it is. Keep a note that must never leave out of the conversation.

## What it changes

Nothing without your yes. A change shows as a difference, with Apply and Reject, and it can be undone. In a vault that you do not trust, the assistant only reads.

Select some text, then ask: summarize, rephrase, correct, translate, explain, make a diagram. The answer takes the place of the selection once you accept it, goes below it, or becomes a note. The actions can be changed in Settings, section AI.

## What stays on your machine

The conversations are in `~/.local/share/focus`, for each vault, unless the settings say not to keep them. The [[search-syntax|search by meaning]] uses a model on your machine, unless you choose an online service in the settings and say yes to it for this vault.
