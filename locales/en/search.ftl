search-placeholder = Search the vault
search-searching = Searching…
search-no-results = No results
search-results-count =
    { $count ->
        [one] { $count } result in { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
       *[other] { $count } results in { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
    }
search-results-truncated = Results cut at { $limit } notes. Narrow the query.
search-option-case = Match case
search-option-word = Whole word
search-option-regex = Regular expression
search-sort-relevance = Relevance
search-sort-path = Path
search-sort-newest = Newest first
search-sort-oldest = Oldest first
search-tags-empty = No tags in this vault.
search-empty-title = Search your notes
search-empty-hint = Type words, or a phrase in quotes. Operators such as tag: and path: narrow the search.
search-none-hint = Try fewer words, or turn off match case and whole word.
search-clear = Clear the search
search-hint-open = Open
search-meant = Did you mean “{ $words }”?
search-ask = Ask the assistant about “{ $words }”
search-diag-unclosed-quote = Unclosed quotation mark
search-diag-invalid-regex = Invalid regular expression: { $detail }
search-diag-unknown-operator = Unknown operator { $name }: searched as text
search-diag-missing-value = { $operator } needs a value
search-diag-unclosed-parenthesis = Unclosed parenthesis
search-replace-toggle = Replace across the vault
search-replace-placeholder = Replace with
search-replace-reading = Reading the notes…
search-replace-summary =
    { $lines ->
        [one] { $lines } line to change in { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
       *[other] { $lines } lines to change in { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
    }
search-replace-no-terms = The query has no text to replace.
search-replace-done =
    { $count ->
        [one] Replaced { $count } occurrence in { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
       *[other] Replaced { $count } occurrences in { $files ->
            [one] { $files } note
           *[other] { $files } notes
        }
    }
search-meaning-empty-title = Search by meaning
search-meaning-ai-off-hint = The AI features are off in Settings › AI. Search by meaning needs them on, with its own switch in Settings › Search.
search-meaning-not-local-hint = The address { $address } is not on this machine. Enter a local address such as http://127.0.0.1:11434/v1, or choose an online service, in Settings › Search.
search-meaning-goes-to = What you search is also sent to { $service }
search-meaning-ask = See the question
search-meaning-trust = See what was found
search-meaning-not-sealed = The address { $address } does not start with https, so nothing is sent there.
search-meaning-unfinished = The other service needs an address and the name of a model. Enter both in Settings › Search.
search-meaning-untrusted = { $service } gets nothing from this vault until you trust it.
search-meaning-unasked = Nothing goes to { $service } before you say yes for this vault.
search-meaning-declined = You said no to { $service }: nothing of this vault goes there.
search-meaning-waiting = { $service } asks to wait { $wait }: { $done } of { $total } notes are indexed
search-meaning-spent = The words of today for { $service } are used up. { $done } of { $total } notes are indexed, and the rest goes on tomorrow.
search-meaning-question-spent = The words of today for { $service } are used up, so this search was not sent.
search-meaning-offline = { $service } does not answer. Check the network.
search-meaning-no-key = There is no key for { $service }. Type it in Settings › Search.
search-meaning-key-refused = { $service } refused the key.
search-meaning-no-credit = The account at { $service } has no credit left.
search-meaning-busy = { $service } has too many requests at the moment.
search-meaning-unknown-model = { $service } does not have the model { $model }.
search-meaning-secrets-unread = The secrets of the engagements cannot be read, so nothing is sent.
search-meaning-words-go-on = The search by words goes on.
search-meaning-open-settings = Open the settings
search-meaning-loading = Reading the index of meanings…
search-meaning-indexing = Indexing for search by meaning: { $done } of { $total } notes
search-meaning-unreachable = No answer from the embeddings server at { $address }. Start Ollama, LM Studio or llama.cpp with the model { $model }, or change the address in Settings › Search.
search-meaning-refused = The embeddings server refused the request: { $detail }
search-meaning-unreadable = The answer of the embeddings server could not be read: { $detail }
search-meaning-retry = Try again
search-meaning-similarity = Similarity between the query and the closest passage, from 0 to 1
search-consent-title = Send the text of your notes to { $service }?
search-consent-detail = The service at { $address } would get the text of this vault. Notes: { $notes }. Words: about { $words }. After that it gets each passage that changes, and what you search. Focus hides the secrets that it recognizes. Engagements, hidden notes and excluded folders stay here. The service may charge you for it.
search-consent-yes = Send the text
search-consent-no = Send nothing
