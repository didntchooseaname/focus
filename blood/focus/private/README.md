# focus.private

Folders and files that only their owner may read. It is a package of its own so that all that keeps something of a note outside the vault does it in one way.

- `ensure_folder` makes a folder and those above it that are missing, closed from the start: nobody can look in between.
- `write_file` puts a whole file in place, for its owner only, also over one that others could read.
- `close_folder` takes the rights of the others off a folder that exists. It asks everything of the folder that it has open, and never follows a link, never touches what is no folder, nor what belongs to another user, even for the administrator. What it cannot do is no failure: Focus starts all the same.

A file system without rights, that of Windows or of the tests in memory, is left as it is: there, the folder of the user is already closed to the others.
