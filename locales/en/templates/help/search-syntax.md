# Search

Ctrl Shift F looks in every note while you type. Back to [[index|Help]].

## Words

All the words have to be in the note. Capitals and accents only count once you type one.

| You type | Finds |
|---|---|
| `golden ticket` | notes with both words |
| `"golden ticket"` | notes with these words in a row |
| `golden OR silver` | notes with one or the other |
| `golden -silver` | notes with the first and without the second |
| `(golden OR silver) -lab` | parentheses group |
| `/CVE-\d{4}-\d+/` | a regular expression |

## Operators

| Operator | Looks in | Example |
|---|---|---|
| `tag:` | tags, with those under them | `tag:red-team` |
| `path:`, `file:` | the path, the name of the file | `path:Projects` |
| `title:`, `heading:` | the title, the headings | `heading:Summary` |
| `task:`, `task-todo:`, `task-done:` | tasks, those to do, those done | `task-todo:report` |
| `prop:` | the properties | `prop:status=ready` |
| `content:` | the text only | `content:budget` |
| `line:`, `block:`, `section:` | words in the same line, the same block, the same section | `line:(golden ticket)` |

An operator is for the word that follows it, or for all that is in the parentheses that follow it. One that does not exist is searched as text, and the panel says so. A block is a paragraph, a list, a table or a piece of code; a section goes from one heading to the next.

When no note matches, the panel offers the nearest word that your notes have.

## Search by meaning

Under the notes that have the words come those that are close in meaning, whatever words they use. This needs a model. With one on your own machine, such as one that Ollama runs, no note leaves it. An online service works too: it gets the text of your notes, with the secrets hidden, and what you search. Focus asks you first, for each vault, and says how much would go. Settings, section Search, has the choice, the limit of words per day, and the buttons that stop it and discard the index.

With the AI on, a row under the results asks the assistant about the words of the query. Choose it, or press Ctrl Shift Enter in the field. Enter alone sends nothing.

## Replacing in the vault

Ctrl Shift R adds a second field. Every line that would change is listed as it is and as it will be, and you can leave out a line or a whole note. Nothing is written before you say so, and one press undoes all of it. With a regular expression, `$1` is its first group.
