# focus.ai

The assistant: the providers, the tools and what is kept. `focus.redact` hides what must not be sent.

- `client.blood`: `Client.chat_stream`, one answer of a model with its retries; `models`, `balance`.
- `agent.blood`: `run_turn`, one question with the tools it takes. `ToolHost` is the service that
  describes them and runs them; `focus.tools` has those of Focus.
- `wire.blood` and `wire/`: the formats of the two protocols (OpenAI and Anthropic), the reader of the
  streams, and the calls that DeepSeek sometimes writes as text.
- `transport.blood`: what is asked of a provider. The root of the program gives `focus.http.Http`.
- `mcp.blood` and `mcp/`: the servers of the Model Context Protocol, one or many. The layer
  `ToolHost.WithServers` adds their tools to those of Focus; `ToolConsent` decides what each of them gets, or that it does not run.
- `secrets.blood`: where the keys are. `focus.keyring` holds them.
- `embed.blood`: the vectors of a text. `embed/`: the online services that have some (`EmbedService`), and the form of what each takes and answers.
- `conversations.blood`: the conversations as files. `prompts.blood`, `pricing.blood`, `config.blood`.

## What it promises

- A key goes to `curl` on its standard input and to the keyring over the bus of the session, never on a
  command line, in a log or in a message. `Show` hides it. The echo of a key in an answer is masked.
- What is in the place of a key and has a space, a control character or a letter outside ASCII is no key: it may be a
  passphrase, and no server gets it. `ApiKey.find` and `Secret.find` fail and tell where it is, never what it is.
- A request has a time limit, an answer a size limit, and no redirection is followed.
- A key never travels in clear. With a key, an address without TLS is accepted on this machine alone:
  `Error.KeyInClear` comes before anything is sent, and `Config.exposes_key` tells it from the settings.
  Without a key such an address is accepted anywhere, for a model server of the local network.
- `Embedder.local` takes an address of this machine alone. `Embedder.online` is for a service that the reader chose, over
  TLS except on this machine; `focus.meaning` asks the reader first, and says there what each service takes.
- The key of OpenAI is the one of the assistant. The others have one of their own, and "other address" one for each
  address: `Secret.EmbedKey` keeps them apart in the keyring, so that a key never goes to another address.
- A server of tools gets a short list of variables and its own settings, never the keys of Focus. No
  shell reads its command. It is stopped with the programs it started.

## Choices

- TLS is the one of `curl`. The package `tls` of Blood is not audited and must not carry a key.
- `http.SseParser` is not used: a line of a provider can be longer than its limit, and `http` brings the
  right to open sockets into the package that holds the keys.
- `grammar` is not used: it needs the tokens of the model, which a provider does not give.
- Requests and answers are records with `@derive(std.Json)`. What a provider adds is ignored.

## What differs from the Rust version

- A server that asks to wait more than a minute fails at once, with the wait it asked for.
- A key is not sent to another machine without TLS. The settings that say so are kept, and the request fails
  with a text that explains it.
- An address without a scheme is not one of this machine.
- Any text in the place of a key was sent as one. It is refused now, and so is a token of the synchronization.
- A refusal keeps the reason that the server gives (`Error.told`), in one line of 300 characters without the key. It was
  lost for 401, 402, 429 and the failures of the server: a key that had expired was only a key that was refused.
- A limit of requests that says `insufficient_quota` is an empty account: it is not asked again.
- About the vault, a model says what the notes say. It writes, explains and suggests with what it knows too, and says so where
  that could be taken for a note. It was told to keep to the notes, and refused the rest.
- A model answers in the language of the question unless a setting says otherwise. The language of a note is told for Arabic
  and Chinese too, and is not taken for English when nothing tells it.
- The names of the tools are unique across all the servers, and the servers start at the same time.
- A stopped server gets SIGTERM alone, then its whole group is killed.
- A list of conversations skips a file whose name is not its identifier.
- The DeepSeek key is found under the two names it had, then in its old file.
- `Secret.forget` fails when the keyring did not give the secret up.
- The keys of Windows are out of reach: its store needs foreign functions. `Secret.find` finds the
  environment variables there.

Six tests of the Rust version talk to real providers. They are not here: no test uses the network.
