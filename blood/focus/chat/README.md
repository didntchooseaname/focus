# focus.chat

The assistant of a window, without the window: `focus.view.assistant` draws it. `Chat` has two tasks, one that
talks with the model and one for what is quick beside it, and tells what happens through a `focus.wire.Wire`.

- `chat.blood`: `Chat`, what is asked of it and the `News` that it tells. A turn has a number.
- `talk.blood`: one turn after the other. The servers of tools keep running between two turns.
- `veil.blood`: `Veil` hides the secrets from the model and puts them back in what it says.
- `consent.blood`: the user is asked before a note is changed or a tool of a server runs.
- `tools.blood`: the tools of `focus.tools` for the notes and the vault, behind the veil.
- `chores.blood`: the keys, the models, the conversations on the disk.

## What it promises

- The window never has a key: it is found, kept and used here.
- With `Question.hide`, no secret that is known or has the form of one goes to the provider: not in the
  question, the notes, the results of the tools or their failures. When the secrets of an engagement cannot
  be read, nothing is sent.
- The model gets the tools of the notes and of the vault, and none of the engagements or of the window.
- A change waits for the user. A turn that is stopped refuses it.

## What differs from the Rust version

- A server of tools never reads a hidden secret without the user: a call that names one is shown first,
  with the secret, even when its tool is allowed for good.
- When the secrets to hide cannot all be read, nothing is sent and the reader is told which file is wrong.
- The servers of tools start once for a conversation, not once for each question.
- A lone `‹` in an answer shows at once: it does not hold back the rest of the text.
- The key does not go through the window.
