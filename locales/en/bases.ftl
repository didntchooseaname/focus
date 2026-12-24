# The tables of notes, over the views of a `.base` file.

bases-view = View shown
bases-new = New table of notes
bases-first-view = Table
bases-made = Made the table { $name }.
bases-filter = Filter the rows
bases-columns = Columns
bases-count =
    { $rows ->
        [one] { $rows } row
       *[other] { $rows } rows
    }
bases-making = Making the table…
bases-empty = No note is in this view: its filters leave all of them out.
bases-none = No row has these words.
bases-sort-up = Sort ascending
bases-sort-down = Sort descending
bases-sort-none = Do not sort by this column
bases-group = Group by this column
bases-earlier = Move towards the start
bases-later = Move towards the end
bases-hide = Hide this column
bases-fit = Fit the width to the contents
bases-summary = Summary
bases-summary-none = No summary
bases-ascending = ascending
bases-descending = descending
bases-edit = Edit
bases-clear = Empty the cell
bases-cell-empty = empty
bases-cell = { $column }: { $value }
bases-unkept = Changed here only: the file is written in a way that Focus leaves alone.
bases-odd = The note writes this property over several lines. Change it in the note.
bases-fixed = This cell comes from a formula or from the file itself. It cannot be written here.
bases-not-number = Write a number, such as 12 or 3.5.
bases-not-date = Write a date, such as 2025-06-20.
bases-not-datetime = Write a date and a time, such as 2025-06-20T10:30.
bases-no-day = There is no such day.
bases-no-time = There is no such time.
bases-error-row = { $expression } has no value for { $path }: { $detail }
bases-error-cycle = These formulas need one another: { $names }
bases-error-chain = Too many formulas need one another in a line.
bases-error-summary = This base has no summary named { $name }, which { $column } asks for.
bases-code = Show the code
bases-open-file = Open { $path }
bases-missing = There is no base { $path } in the vault.
bases-not-rewritten = The note was not changed: its block says something else now, or the note is only read.
bases-view-kind = Focus shows this view as a table: it does not know the type { $type }.
