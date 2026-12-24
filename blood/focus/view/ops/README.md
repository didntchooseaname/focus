# `focus.view.ops`

The panels of the engagements. They follow the rule of `../README.md`; `focus.operating` does what takes time.

- `panel.blood`: what the panels hold, their messages, their wishes, and what the news of `focus.operating` change. `menus.blood`: what the menus offer. `words.blood`: choices and failures in words.
- `side/`: the panel at the side of the window: the engagement and its state, an entry for the journal, the screens, the target, the clock or the exam, the variables. `clock.blood` is what the clock says.
- `overview/`: the figures, the checklist, and what is the worst, the furthest and the last. `create/`: the dialog that starts an engagement.

- `table.blood`: what the tables share. The rows are those of `focus.view.list`, and what belongs to the chosen one is beside them, or in their place when the page is narrow.
- `hosts/`: the hosts, the proofs taken on the chosen one, and the lists and the scans that add some.
- `findings/`: the findings and their filters. `body.blood` is the text of the chosen one, `entries.blood` what it has several of, `rating.blood` its score.
- `credentials/`: the credentials, the one that is chosen with its secret hidden, and the form that adds one.
- `journal/`: the journal, its filters, the entry that is chosen, and the table for a spreadsheet.
- `commands/`: the commands of the notes with the values of the engagement in them, what one is made of, and what can be done with it.
- `report/`: what goes in the report, how it reads, and what is made of it.
- `frame.blood`: what is done once per frame.

## For the window

- `Panel.new`, `follow` when the settings change, `resize` with the room of the page, `tick` once a second while `is_ticking`.
- `side` draws the side panel, `screen` the page once `set_screen` says which, `line` the line of the status bar, `over` the menu and the dialog, last in the root. `Spot.id` needs to know where they are.
- `Wish.Do` goes to `Operator.do`, and its number to `Panel.wait_for` with what it is about; `Wish.Create` likewise. Every news of the operator goes to `Panel.hear`.
- `Wish.ChooseFile` and `Wish.ReadClipboard` are answered by `Panel.take_source`.
- `Panel.settle` once per frame, after `resize`: the text of a finding is laid out with the fonts of the window, and what was typed is in it only then. It gives wishes too. `Panel.leave`, then `settle`, before the window shuts and when the reader saves. The window shuts once `Panel.unsaved` says `Nothing`; when it says `Refused`, `Panel.show_refused` goes to the text that waits for the reader.
- `Wish.Find` goes to `Operator.find`, and its number to `Panel.wait_for`. The commands are looked for when their screen shows, and again when the notes or the values change. `Wish.OpenLine` has a path from the root of the vault.
- `Wish.Export` asks where to write a text, and offers a name.
- `Wish.ExportReport` has the path of a report that is saved. `Wish.SysReptor` opens the card of `focus.view.sysreptor`.
- `Panel.context` has the values of the variables, for the code of the notes. It holds secrets.
- `Panel.values_in` gives the values in the code of a note, for `Page.tell_values`: again for each version of the page, and when the engagement or the settings change.
- `Panel.begin` goes to where something is begun, for another part of the window. `Panel.host_lines` and `Panel.variable_lines` have what a list of choices offers, without a secret.

## What differs from the Rust version

- After the question, the window offers to take an engagement back from the trash.
- The entries of `/` for the engagements work. They were shown as not available.
- The scope is written when its field is left too, and not only with Enter. Escape brings back what the note has, in this field and in those of the variables.
- What is being written stays when the notes change on the disk.
- An entry of the journal that could not be written comes back to its field.
- A secret that is hidden is not in a field, so that it cannot be edited blind.
- The name of a variable that a command cannot use is told under its field, and not in a message.
- The checklists, the kinds and the exams of the dialog are in menus, which the keyboard opens.
- An engagement or a note that cannot be read is told, with the reason.
- A secret variable is hidden even when it follows no credential.
- The hosts to add are read while they are written, without a button. The form with a field for each property is gone: a line has the address and the name, a table with titles has the rest.
- There is one import: what a scan is shows in it. It is read from the clipboard or from a file, so that no box has to hold it, and `Ctrl+V` on the table does it too.
- The chosen host shows its services, and is the one that the arrows are on. Enter opens its note, and the letters that are typed reach an address.
- The usual names of a proof are a press away. A proof that could not be written stays in its fields.
- A host without a name or a system is last in both orders, and a network is among the addresses.
- The text of a finding is written where it is read, with no preview beside its source. It is written in the note when it is left; when the note changed meanwhile, the text stays and says so, even once another finding is chosen.
- A finding shows its text, its properties or its score, each on its own. There was one long form, and the score had a panel of its own.
- The table of the findings goes in the order of any of its columns. The filter by weakness knows what people call them, such as `xss`.
- The hosts of the engagement are offered as systems of a finding. The name of a weakness is beside its number.
- A vector can be written or pasted, and the metrics follow it.
- The last credential is the first of the table. The chosen one shows its notes and the hosts that it names, and `Ctrl+C` copies its secret without showing it.
- A credential is added with where it comes from and where it works. When it is there already or cannot be written, the form keeps what was typed and says why.
- The secret that is copied is told apart from the other texts, so that the window can keep it out of a history.
- The journal is a screen like the others. It opens at its last entry, and goes to a new one unless another is being read. Its filter knows no capitals and no accents.
- An entry is read whole beside the rows. The filter by target offers the addresses in their order.
- The field of the commands keeps the keyboard while the arrows go through them, and Enter copies the one they are on. The whole command is beside the rows, with what its variables are worth.
- A variable without a value stands out in a command. A command that has a secret is copied as a secret.
- A command is shown as it is written when no engagement is open.
- The report is made by itself when its screen shows, when a choice changes and when the notes do. There was a button. A report exported as HTML or PDF is saved first, without being asked.
- The notes that the report leaves out are named. A report that could not be saved says why, where the button is.
- A table is one stop of `Tab`: the arrows go through its rows, and what is beside them comes next.
- Why the system refused a file is said in the language of the reader.
- The overview puts its lists side by side when the page is wide.
- An entry can be added from the screen of the journal, with its target. There was only the field of the side panel.
- What works in a head of a screen has its words where they have room, and else its icon with the words in a tip.
- The clock counts in days once an engagement has run for more than one, and the overview says its deadline as a date of the language. There were hours without end, and the deadline as it is in the note.
- Each field of a new engagement and of the side panel has its name over it, and what it takes in it.
