# focus.desk

Keeps the disk away from the window. A vault has one owner, a task that takes orders in turn; the window
asks, goes on, and hears the news when they come.

- `desk.blood`: `Desk`, what can be asked (`Order`) and what is told (`News`).
- `act.blood`: `Act`, what is changed other than the text of a note, and what came of it.
- `keeper.blood`: the task that owns the vault. Saves and changes happen there, one after the other.
- `relay.blood`: `act`, `save`, `take_in` and `keep_version`, for a task that waits for what comes of it, such as the
  tools of the assistant. The window hears what changed, not that it was asked.
- `helpers.blood`: the tasks that own nothing: one looks at the disk and cares for the versions, one reads
  notes, one waits for what other programs change. None of them holds up a save.
- `steps.blood`: `Steps`, the same work one thing at a time, for a test that chooses what is done first.
- `carrier.blood`: the task that copies what is given to the vault, by `Attach` and `BringIn`. The keeper only
  gives the copies their names, so that a long one holds up no save. `News.Copying` says how far it is, `halt`
  stops it, and the opening of another vault gives it up. `Acted.Arrived` has what became of each thing;
  `TakeBack` puts what is new in the trash, and the base of an `Acted.Made` too.

      let desk = Desk.new()?
      defer desk.release()
      desk.work { =>
          desk.ask(.Open(opening))
          // when desk.descriptor() can be read:
          for news in move desk.news() { .. }
      }

`Order.Follow` can be asked at each change of the settings: what is as it was costs nothing. A vault that takes
other patterns is scanned and watched again, and what was begun with the ones before is dropped. The versions are
shortened to their settings when a vault opened, when these change and each hour. Give `Versions` also when the
reader wants none, with `enabled: false`: those that are there follow the notes and can be removed.

`work` ends once all that was asked is done, so a save is never cut by the end of the program. The task that
watches the disk sees the end within a second: a program that has nothing else to do can call `finish` and
exit without it.
