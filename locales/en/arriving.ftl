# What comes to Focus from outside its window: addresses, files, and lines from a terminal.

arriving-bad-name = Address not followed: { $path } is hidden, or has characters that do not show
arriving-too-long = Address not followed: what it carries is too long
arriving-nothing-copied = Nothing written: the address asks for what was copied, and no text was copied
arriving-new = New note
arriving-changes = This note is there already, and changes
arriving-loose = { $path } is in no vault that Focus knows. Open its folder as a vault to read it.
arriving-missing =
    { $count ->
        [one] Not found: { $path }
       *[other] { $count } files were not found, { $path } among them
    }
arriving-one-vault = A window shows one vault. Not opened: { $names }

arriving-capture-empty = there is no text to add
arriving-capture-too-long = the text is longer than { $size }
arriving-capture-not-text = what was read is not text in UTF-8
arriving-capture-unread = the text could not be read: { $detail }
arriving-capture-no-vault = no vault was opened yet, or the last one is gone. Open one in Focus first
arriving-capture-settings = the settings cannot be read, and they say which note takes the line: { $detail }
arriving-capture-unanswered = the window did not say whether it wrote it. Look in the note before you add it again
