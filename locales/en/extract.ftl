extract-name = Name of the new note
extract-stays = “{ $source }” keeps a link to it.
extract-links =
    { $count ->
        [one] { $count } link of another note will follow.
       *[other] { $count } links of other notes will follow.
    }
extract-yes = Move
extract-nothing = Select what goes to the new note, or put the caret under a heading.
extract-done = Moved to “{ $name }”
extract-cut-question = A part of “{ $from }” was going to “{ $to }”, and the change was cut
