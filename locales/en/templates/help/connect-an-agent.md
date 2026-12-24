# Connect an agent

An agent such as Claude Code can search, read and, if you allow it, change your vault. It talks with `focus-mcp`, a program that comes with Focus, over the Model Context Protocol. Back to [[index|Help]].

```mermaid
flowchart LR
  A[Agent] --> B[focus-mcp]
  B --> C[Vault]
  B --> D[Window of Focus, when it is open]
```

## Declare it

Settings, section AI, has the command for the vault that is open, with a button that copies it. For Claude Code it looks like this:

```text
claude mcp add --transport stdio --scope user focus -- focus-mcp --vault "$HOME/notes"
claude mcp list
```

## Read only, or with changes

| Command | The agent can |
|---|---|
| `focus-mcp --vault <path>` | search and read |
| `focus-mcp --vault <path> --write` | also make, change, rename and throw away notes |

> [!warning] With `--write`, Focus asks nothing
> The only question is the one that your agent asks before it uses a tool. Give it to an agent that you would let write in the vault, and keep a copy of the vault.

## What leaves your machine

What the agent reads goes to the provider of the agent, under its terms. Passwords and hashes of an engagement are hidden, unless the command has `--reveal-secrets`. A note that must never leave has no place in a vault that an agent reads.

## In the window

When Focus is open, the agent can ask which note shows, open one, search, and insert text where the caret is, in a vault that you trust. The bar at the bottom says that an agent was there. Settings, section AI, can turn this off.
