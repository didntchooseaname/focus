# The panels of the vault beside the files: tags, bookmarks, tasks and the calendar.
vault-tags-filter = Filter the tags
vault-tags-none = No tag has these letters.
vault-tags-by-use = Most used first
vault-tags-search = Show the notes
vault-tags-rename-hint =
    { $notes ->
        [one] Enter renames it in { $notes } note, with the tags under it. Escape leaves it.
       *[other] Enter renames it in { $notes } notes, with the tags under it. Escape leaves it.
    }
vault-tags-not-renamed = The tag was not renamed: { $detail }

vault-bookmark-removed = { $name } is no longer a bookmark
vault-bookmark-added = { $name } is a bookmark now
vault-bookmark-gone = { $name } is not in the vault any more. Its bookmark stays in case it comes back.
vault-recent-remove = Remove from this list
vault-recent-removed = { $name } is no longer in the recent notes
vault-recent-clear = Clear the recent notes
vault-recent-cleared = Recent notes cleared
vault-menu-up = Move up
vault-menu-down = Move down

vault-tasks-to-do = To do
vault-tasks-filter = Filter the tasks
vault-tasks-none = No task has these words.
vault-tasks-all-done = Nothing is left to do.
vault-tasks-none-done = No task is done yet.
vault-tasks-not-changed = The task was not changed: { $detail }

vault-cut-links-question = Links to “{ $to }” were being written, and the change was cut
vault-cut-undo-question = Notes were getting their old text back, and the change was cut
vault-cut-texts-detail =
    { $count ->
        [one] { $count } note is still to be changed.
       *[other] { $count } notes are still to be changed.
    }

panels-links-from-none = No note links here yet. Write [[{ $title }]] in another note to link to this one.
panels-links-to-none = This note links to nothing yet. Type [[ in its text to choose a note.
panels-links-link-all =
    { $count ->
        [one] Link the mention
       *[other] Link the { $count } mentions
    }
panels-links-link-note = Link the mentions of this note
panels-links-part-gone = “{ $part }” is not in this note any more
panels-links-linked =
    { $count ->
        [one] { $count } mention is a link now
       *[other] { $count } mentions are links now
    }
panels-links-pointed =
    { $count ->
        [one] { $count } link leads to { $name } now
       *[other] { $count } links lead to { $name } now
    }
panels-links-left =
    { $count ->
        [one] { $count } note was left as it was. { $detail }
       *[other] { $count } notes were left as they were. The first: { $detail }
    }
panels-links-not-written = The links were not written: { $detail }
panels-links-point = Lead to { $name }
panels-links-copy-address = Copy the address
panels-links-copy-name = Copy the name

panels-info-reading = Reading time
panels-info-reading-minutes = { $minutes } min
panels-info-tasks = Tasks done
panels-info-tasks-done = { $done } of { $total }
panels-info-versions = Versions
panels-info-versions-off = Not kept
panels-info-copies = Copies in conflict
panels-info-empty = Empty

panels-broken-filter = Filter the broken links
panels-broken-none = No broken link or note has these letters.

panels-near-title = Close in meaning
panels-near-below =
    { $count ->
        [one] { $count } note close in meaning
       *[other] { $count } notes close in meaning
    }
panels-model-asked = Asking the server for the model…
panels-model-fetching = Fetching the model: { $done } of { $total }
panels-model-fetch = Fetch it with Ollama
panels-model-missing = The embeddings server does not have the model { $model }. With Ollama, you can also type: ollama pull { $model }
panels-model-not-fetched = The model { $model } was not fetched: { $detail }

panels-replace-start = Type what to look for above, and what takes its place under it.
panels-replace-groups = Replace with… ($1, $2)
panels-replace-in-a-row = Here the words have to follow each other. Write OR between them to replace each one.
panels-replace-take = Replace here
panels-replace-leads = A link of this line will lead elsewhere
panels-replace-leave-all = Leave all out
panels-replace-take-all = Take all
panels-replace-apply = Replace { $count }
panels-replace-delete = Delete { $count }
panels-replace-writing = Writing…
panels-replace-left-out =
    { $count ->
        [one] { $count } line is left out
       *[other] { $count } lines are left out
    }
panels-replace-links =
    { $count ->
        [one] { $count } line changes where a link leads
       *[other] { $count } lines change where a link leads
    }
panels-replace-kept =
    { $count ->
        [one] { $count } match stays: it is a name, a number or a date
       *[other] { $count } matches stay: names, numbers and dates
    }
panels-replace-more = These are the first lines. Replace them to see the rest.
panels-replace-not-done = Nothing was replaced: { $detail }
panels-replace-cut-question = “{ $words }” was being replaced with “{ $with }”, and the change was cut

panels-given-attached =
    { $count ->
        [one] { $count } file is with the attachments.
       *[other] { $count } files are with the attachments.
    }
panels-given-there =
    { $count ->
        [one] { $name } is there already.
       *[other] { $count } are there already.
    }
panels-given-refused = { $name } was not copied: { $detail }.
panels-given-others =
    { $count ->
        [one] { $count } other was not copied either.
       *[other] { $count } others were not copied either.
    }
panels-given-stopped =
    { $count ->
        [one] Stopped: { $count } was not copied.
       *[other] Stopped: { $count } were not copied.
    }
panels-given-back =
    { $count ->
        [one] { $name } is in the trash of the vault.
       *[other] { $count } files and folders are in the trash of the vault.
    }
panels-given-stays =
    { $count ->
        [one] { $name } was changed since, and stays.
       *[other] { $count } were changed since, and stay.
    }
panels-given-nothing = Nothing was copied: { $detail }
panels-given-picture = The picture
panels-given-copying = Copying: { $count } ({ $size })
panels-search-more = { $count }+ in { $files }+ notes
panels-search-unread = Some notes were not read. Narrow the query.
