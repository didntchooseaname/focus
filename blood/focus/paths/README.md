# focus.paths

One form for the paths of every system: names with `/` between them, `C:/Users/doc/notes` and `//nas/share/notes` on Windows, which opens them as well as its own. The paths of a vault are compared, cut and joined as text all over Focus, and that is only right if they are written in one way.

- `slashed` gives that form to a path that comes from the system: a variable, the command line, a dialog, `walk`, `watch`. A long path (`\\?\C:\..`) loses its mark, which `std` puts back where it is needed, and the letter of a disk is a capital.
- `real` is `std.sys.Fs.resolve` in that form. Nothing else calls `resolve`. A last name that is not there is no failure.
- `real_named` also gives the folders the names that the disk has, since Windows opens `c:/NOTES` as well as `C:/Notes`. It lists every folder on the way: it is for what is opened once, a vault, and for what guards a secret.
- `join`, `normalize`, `parent` and `is_whole` know the disks and the shares. `std.path.join` is enough below a folder that has the form already, for a name that is not a whole path.
- `from_address` is for what an address holds, where a slash comes before the disk (`file:///C:/notes`).
- `below` is the path of a file from a folder, or nothing when it is not in it.

`name_fault` tells why a name is refused by a system or another, and `names_fault_in` looks at every name of a path: on Windows a name that comes from outside, a program or a repository, can hide a way out (`a\..\..\x`), a stream (`Note.md:x`) or a device (`CON`). It is asked before the disk is.

Elsewhere than on Windows a backslash is a letter like any other, and nothing changes.

The functions in `_in` take the system, so that the tests see Windows from Linux.
