# focus.history

The versions of the notes of a vault, how two texts differ, and how they merge.

- `diff.blood`: `diff(old, new) -> Vec<DiffLine>`.
- `line.blood`: `changed_parts(a, b)`, each word that differs in two forms of a line, or nothing when more than half
  of it changed; `folds(line, columns)`, the rows that a line takes in a room; `pieces(..)`, a row with its marks.
- `merge.blood`: `merge(base, ours, theirs) -> Option<str>`; `Lines`, a half-open range of lines.
- `sides.blood`: `Sides.new(left, right)`, two texts in blocks, and `Sides.merged(takes)`.
- `copies.blood`: `conflict_copy(file_name)`, the names that synchronization programs give to second
  copies, and `copy_name(file_name, at)`, the one that Focus gives.
- `store.blood`: `History.open(dir, config)`, then `keep_file`, `keep_bytes`, `list`, `read`,
  `move_note`, `move_notes`, `move_folder`, `prune`, `clear` and `size`. A `History` is a folder and its settings,
  so it can be cloned and used from several tasks: each change takes the lock file of the store.
  `keep_all` keeps the texts of many notes under one lock and waits until the disk has them. Use it
  before a text is replaced or removed: what `keep_bytes` made may be lost with the power.

Keeping a text looks at the content that the store has for it, and writes it again when it is torn
or missing: after a power loss a version can be listed without its content.

The search for the shortest script is the one of the package `diff`. When several scripts are as
short, it may keep other lines than the Rust version did. Over 3,056 comparisons, the number of
changed lines is always the same. On the 56 revisions of the documents of this repository, 53 scripts
and every merge are the same. In 3,000 made up texts of a few lines repeated often, 82 merges differ:
25 succeed only here, 46 succeed only in Rust, and 11 give other texts.

## Tests that are not here

"Processes writing together lose no version" needs a test that starts itself as another program,
which `blood test` cannot do. The lock is on an open file and not on a process, so
"tasks writing and pruning together lose no version" takes it the same way.
