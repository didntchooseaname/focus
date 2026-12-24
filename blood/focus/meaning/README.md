# focus.meaning

Keeps the search by meaning of a vault up to date beside the window, and answers it. `focus.semantic` cuts
the notes and compares the vectors; `focus.ai.Embedder` asks for them: a server on this machine, or an online
service that the reader chose and said yes to.

```blood
let m = focus.meaning.Meaning.new()?
// in a task, with the server of the settings:
provide { focus.http.Http.Curl(focus.http.curl_environment()), focus.meaning.Vectors.Asked } { m.serve() }
m.set_up(.On { address, model })                  // or .Off, .AiOff, .Online(online); again at each change of the settings
m.open(vault.reader(), root, .Some(cache))        // the folder of the cache of this vault
m.catch_up()                                      // the vault changed
let number = m.ask("how to prune roses", 20)      // stops the question of before
for news in move m.news() { .. }                  // once m.descriptor() can be read
```

- With the server of this machine, which is the default, no note leaves it. An address elsewhere is refused before
  anything is read (`State.NotLocal`), and a redirection is not followed.
- Focus brings no model. It asks a server that the reader has, such as Ollama, LM Studio or llama.cpp:
  `ollama pull nomic-embed-text` is enough for the settings as they come. A model that is missing is told as
  such (`Failure.NoModel`).
- Focus downloads no model by itself. `fetch_model`, which only a press of the reader calls, has an Ollama
  server on this machine fetch the one of the settings: `State.Fetching` tells how much came, `stop_fetching`
  stops it, and `Failure.NotFetched` says in words what went wrong. Another server refuses, and is told so.
- Nothing happens while it is off: no file is opened, no note is read, no request is sent.
- The notes written last come first, 32 passages at a time. The task looks at what the window wants between
  two lots, and starts none while a question waits. It works on one thread.
- Changes are read after 1.2 seconds of quiet, also while the first index is being made. A passage whose
  words did not change keeps its vector, so a letter costs one passage. A note that is moved costs none.
- A server that fails is asked again after 30 seconds, or at `try_again`. What was found stays.
- When a lot is refused and a short text is not, the lot is halved until the passage at fault is alone. That
  one is cut until the model reads it. It never holds up the other notes.
- The index is `meaning.bin` in the cache, for its owner only (0600). It is written at most every 30
  seconds, when it has 512 passages more or a tenth is new, and at the end. A file that is cut, damaged, or
  made with another model is made again.

## Online services

`Setup.Online` has the service, the root of the vault it is for, and what the reader answered (`Standing`). The window
makes it from the settings; nothing in a vault, an address or an imported file can.

- Nothing is sent before `Standing.Agreed`. While it is `Unasked`, the notes are read and counted here, and
  `State.Unasked` says how many notes and words would go. The answer is for one vault and one `Online.reader()`: the
  service, its address, the model and the size of its vectors. Another one of these is another question.
- A vault that is not trusted sends nothing (`State.Untrusted`), and neither does a setup that is for another vault.
- `leaving.blood` says what goes. The secrets are hidden by `focus.redact`, as for the assistant, with those of every
  engagement. When these cannot be read, nothing goes. The notes of the engagements, the hidden ones, and links that
  lead to one or out of the vault stay here. So do the files that the vault leaves out: they are not in its list.
- A question is sent too, hidden in the same way, once the typing rests for 700 ms. The same question is not sent twice
  in a row.
- `meter.blood` counts the words of a day (in UTC) for all vaults together, in one file. A twentieth of the limit is
  kept for questions. When that file cannot be written, the count lasts until Focus closes.
- Three lots go at a time. After a 429 or a fault of the server, the next try comes when the server says, and otherwise
  after 2 seconds that double up to 5 minutes. A key that is refused, an account without credit and a model that does
  not exist wait for the reader (`try_again`, `key_changed`).
- Only the passages that changed are sent again, also after a restart. One that is refused is left out, cut first.
- A stop is another setup: what was being asked is cancelled at once. The index stays until `discard`.
- Each service has its file, `meaning-ID.bin`. When a service answers with vectors of another size, the yes is taken back
  (`News.Withdrawn`) and the reader is asked again.

What each service takes was read in its documentation on 24 December 2026. No service was asked for real.

| Service | Model that is recommended | Numbers | Texts in a lot | Documentation |
| --- | --- | --- | --- | --- |
| OpenAI | `text-embedding-3-small` | 1536 | 64 of 2,048 | [guide](https://developers.openai.com/api/docs/guides/embeddings), [reference](https://developers.openai.com/api/reference/resources/embeddings/methods/create), [limits](https://developers.openai.com/api/docs/guides/rate-limits) |
| Mistral | `mistral-embed` | 1024 | 16, no limit is documented | [endpoint](https://docs.mistral.ai/api/endpoint/embeddings), [guide](https://docs.mistral.ai/inference/embeddings/text-embeddings), [model](https://docs.mistral.ai/models/model-cards/mistral-embed-23-12) |
| Gemini | `gemini-embedding-2` | 1536, asked for | 32, no limit is documented | [guide](https://aistudio.google.com/docs/embeddings), [reference](https://aistudio.google.com/api-reference/embeddings), [errors](https://ai.google.dev/gemini-api/docs/troubleshooting) |
| OpenRouter | `openai/text-embedding-3-small` | 1536 | 32 | [reference](https://openrouter.ai/docs/api/reference/embeddings), [errors](https://openrouter.ai/docs/api/reference/errors-and-debugging), [routing](https://openrouter.ai/docs/guides/routing/provider-selection) |
| Voyage AI | `voyage-4` | 1024 | 64 of 1,000 | [reference](https://docs.voyageai.com/reference/embeddings-api), [guide](https://docs.voyageai.com/docs/embeddings), [errors](https://docs.voyageai.com/docs/error-codes), [limits](https://docs.voyageai.com/docs/rate-limits) |
| Other address | none | as it answers | 32 | the format of OpenAI |

DeepSeek and Anthropic have no service of embeddings and are not offered. OpenRouter is asked for providers that do not
keep the texts (`data_collection: deny`).

What it tells (`State`, `Failure`, `Near`) is in `focus.semantic`, so a panel that shows it needs no right to
reach a server.

## Services

`Vectors` stands for the server or the service. `Vectors.Asked` asks it, and the tests give their own.

## What differs from the Rust version

- An online service can be chosen. The first version only knows a server of this machine.
- A change made while the index is being made is read at once, not after the last note of the vault.
- Only the passages that changed are asked for again, and a note or a folder that moves asks for nothing.
- One passage that the model refuses no longer stops the search by meaning of the whole vault.
- The file is written when it is worth it, not each time a note is saved.
- A model that is missing is told in words, with what to do, and Ollama can fetch it at the press of a button.
- A canvas is not cut into passages.
