# `focus.app`

The window of Focus.

`focus <folder>` opens the vault of a folder, `focus <file>` shows a file, `focus obsidian://..` follows an address and `focus capture <words>` adds a line to the note of the day. `FOCUS_ASSETS` is the folder of the fonts and the icons, when they are neither beside the program nor in `share/focus` of its tree (`focus.settings.assets_near`), and `FOCUS_CAPTURE_CLASS` names the window otherwise for the scripts that take pictures.

- `App` is what the window shows. It has no hold on the vault: `Reach` has the reader of the vault, which cannot be copied, and `update` borrows it with the desk and the window.
- `App.update` does what one message asks, then lays out the page, so that what is drawn next is ready: a key costs one frame.
- What takes time belongs to `Hands`, on other threads: `focus.desk` owns the vault, `focus.find` finds in it. The window sends orders and hears news through descriptors: it never waits for the disk.
- Each panel is a package `focus.view.<name>` with messages of its own. It changes itself and says what it wishes; the window grants it (`grant`, `grant_files`).
- `find/` is the palette (also for templates, names and quick capture), the bar that finds in a note and the lists that help to write. `marking.blood` is the bar over what is selected (`focus.view.marking`). `panels/` is what each panel asks of the window, `entering.blood` is the way from one vault to another.
- `Keymap` is what each key does, with the keys that the reader chose. A name shown with its keys asks it (`told`).
- `App.attend` is what gets the keyboard once a message is done. A page that was not read yet keeps the keys (`Tab.early`) and gets them with its text.

## What happens to a text

A tab knows the text of its file as it saw it last (`Tab.seen`). A note is saved 800 ms after the last letter, or after about five seconds of writing without a stop, and when another tab shows or the window closes.

When another program wrote the note, the vault refuses the save. The text of the disk is read, and what was changed on both sides since `seen` is kept. When both changed the same lines, nothing is written: a bar asks whose text stays, or keeps both, that of the reader in a copy beside the note. The window does not close before that.

A note that the disk refuses says why over its page, and is tried again every ten seconds (`saves/refused.blood`). Who leaves then is asked first, and the text goes to the versions of the note.

A tab closed before its save stays in `Tabs.leaving` until its text is on the disk.

## What happens to a file

A file is made, renamed, moved or thrown away by the desk (`focus.desk.Act`), once what is written is on its way to the disk. The status bar counts the notes that are changed and can stop that. A change that was stopped or cut is offered again when the vault opens. A tab whose note is gone closes, unless it has words that are nowhere else.

## Going to another vault

The notes that are written are saved first, as when the window closes: a choice that waits for the reader keeps the vault open. Then everything that was about it is forgotten (`forget_vault`), its last settings are written, and those of the other one are read by `focus.prefs`, before the desk opens it. What the desk still tells about the vault before is dropped: `App.openings` counts the vaults that were asked for and did not answer.

## The settings

The panel changes `Prefs.all` and `Prefs.own` itself and says which of them to write. What they mean for the window is in `apply`, done again at each change.

What a button of the settings asks for is a `focus.clerk.Task`. `focus.clerk` has the keys in the keyring, tries the providers, the servers and the repository, and reads and writes the files. A key is never in the settings, nor in a message.

## What a tab shows

A tab has a `Sheet`: a note, a picture of the vault, a table of notes, the graph, or a screen of the engagement. The screens of the engagement share one tab, and no file takes the place of a screen (`is_screen`). A tab can be carried to another place, to the other half, or to an end of the page, which is then in two halves (`halves/carrying.blood`). The way back and forward goes through all of them, and they come back at the next start.

`screens/` has those that are no notes. A picture (`focus.view.picture`) is read by `focus.pictures`, which is told at each turn what still shows (`settle_pictures`). What moves plays while it is in sight (`screens/films.blood`): `settle_films` tells the gallery which films the pages and the viewer show, and holds them when another window has the keyboard or when less motion is asked for. A file that Focus cannot show opens with the program of the desktop, and only when the reader asks (`show_file`).

`screens/tables.blood` has the tables of the `.base` files (`focus.view.bases`), which `focus.tabling` makes on a task. A table that shows is made again when the vault is another one (`settle_tables`), and a note that opens from it goes beside it. It gets the keyboard once its rows are there (`is_making`). What came of a change goes to the table that asked for it (`tell_table`). The pictures of its cards are given back when it does not show.

A ```base block of a note shows its table in the page (`screens/blocks.blood`). Each tab has the tables of its page (`Tab.blocks`), with numbers of their own among those of the tabs. The page and its tables are settled together (`settle_housing`): a table says how high it is, and what is under it moves.

A ```query block has the notes that a search finds, in the page (`Msg.Listing`). Its rows open the notes, and the search goes on in its panel from there.

What stands above the text of a note, its properties, is written by type (`find/properties.blood`): a day in a month, a link and a tag among those of the vault, a box that is turned. What the other notes have there is offered (`find/suggesting.blood`).

The pages of the help are read like notes and are in no vault (`screens/manual.blood`). They share one tab, and a link of one leads to another.

`screens/papers.blood` has the PDF documents (`focus.view.pdf`), which `focus.papers` reads on a task. Each tab has a seat there. A document that does not show gives its pictures back and is let go, and comes back at the same place (`settle_papers`); one that was written again is read again. A link can name a page (`[[Plan.pdf#page=3]]`), the palette goes to one after `:`, and the panel of outlines and `@` have the titles of the document. The settings keep the page of a tab in `caret`, counted from 1, and the points above in `top`.

The pictures in the notes belong to `focus.view.album`, one for the window. After the pages are laid out, `settle_plates` gives those that show what is known of their pictures; a note that is hidden gives its own back, and a closed tab is forgotten. The viewer, the notes and the card of the attachments each have a seat in the gallery, so that none takes the pictures of another.

A secret that is copied leaves the clipboard after 45 seconds, unless something else was copied since (`Msg.ForgetSecret`).

## What moves

A panel that opens or closes slides for 150 ms (`side.blood`), and the page follows at each picture; a tab slides to its new place, for which it has a number of its own (`Tab.key`). What comes over the window fades in and out for 100 ms (`focus.kit.over_window`). The keyboard is in its new place from the first picture: the panel under the page starts with the height of its first row (`FIRST_HEIGHT`), because what cannot be seen cannot have the keyboard. With less motion asked of the desktop, all is there at once.

## What has room

The page keeps 320 points while a panel can step aside for it (`rooms` in `side.blood`). In a window that is too narrow for both panels, the one that was asked for last is there; the other comes back when the window is wider. A panel that the reader opens is there whatever the width. The title bar gives up the words of its search first, and of two halves only the one with the keys shows.

## The engagements

`screens/engagement.blood` gives `focus.view.ops` the settings, the room of the page and the seconds of its clocks, and grants its wishes. `focus.operating` does what takes time. When the settings turn the engagements off, their tab, their page of the right panel and their commands go. The text of a finding is written before the window closes; one that cannot be written keeps it open, and shows (`Panel.unsaved`).

## What leaves the vault and what comes in

`panels/leaving.blood` has the cards that export and import, and the one that takes an engagement out for SysReptor. `focus.transfer` and `focus.exporting` do the work beside the window. An export goes first to the folder of the documents, as the desktop names it. A report is exported once the index knows the note where it was saved.

## A vault from someone else

A vault that opens is looked over (`panels/clerking.blood`) for links that lead out of it and for plugins. When it has some, or too many files to look at all of them, the reader is asked once whether to trust it, and the status bar says that it is restricted. Until then the assistant reads it and changes nothing.

## One window for all the launches

The first launch listens on a socket of the reader (`focus.arriving`), and the next ones give it what they have and end (`calls/launches.blood`). A capture is written by the window that is open, which answers the terminal; without a window it is written at once.

A file of the vault that is open shows in it, one of another vault has that vault open, and one of no vault offers to open its folder. A file that is no note is shown in the tree: a launch never starts another program.

An address (`calls/addresses.blood`) comes from anywhere, a web page too. One that writes shows what it would change and waits for a yes; one of another vault that is known asks to go there; one of a vault that is not known is refused. They come one after the other (`Turn`), and wait while the reader has a question or a form before them.

## The search by meaning

`focus.meaning` keeps the index of the passages up to date, from a server on this machine or an online service. The search panel tells how far it is and what is missing, with one press to mend it (`meaning_setup`, `grant`).

`find/relating.blood` asks the reader before a service gets anything, and keeps the answer with the vault. The question comes by itself to who chooses a service in the settings, as soon as the service has a key. For another address, whose parts are typed one after the other, and at any other time, it comes from the button of the panel or of the settings. The keyboard is on the button that sends nothing. A stop, or an index that is discarded, takes the yes back.

## The graph

`screens/graph.blood` has the graph of the vault, in a tab of its own, and that of the note that shows, at the side. `focus.arrange` lays them out on a task. One that does not show asks for nothing, and one that is still draws nothing (`settle_graphs`).

## The two halves

The page can be in two halves side by side (`halves/`), each with its tabs, its way back and its choice between Edit, Live and Read (`turn_mode`). A note that was read is written in again as it was before (`write_again`). `App.tabs` are always those of the half that has the keys, so that nothing else has to know of the other: `App.beside` has it, and `change_half` has them change places. A message from a half comes in `Msg.On`; what only passes over the half that rests leaves the keys where they are (`act_in`).

A note can be in both. The half that has the keys writes it to the disk, and `mirror` gives the other one the same text at each turn. A save on its way goes with the keys (`hand_over`). `with_tab`, `any_tab` and `save_all` look at the tab that writes, so that no note is written twice.

A window that is too narrow shows the half that has the keys alone. F6 goes from one part of the window to the next (`halves/stops.blood`).

## What another program asks

`calls/agents.blood` listens on the socket of the vault (`focus.link`) when the settings allow it: the MCP server of Focus asks which note shows, opens one, searches, or writes where the caret is. It writes nothing in a vault that is not trusted, nor in a note that is only read. The status bar tells that an agent was there in the last half minute.

## What the desktop says

When an answer of the assistant ends, or waits for the reader, while another program has the keyboard, the desktop says so (`calls/notices.blood`). It says too that the time of an exam runs out, that its report is due and that it is over. The notice has no word of a note. A press on it brings the window to the front, on the panel that it is about, and it goes when the reader comes back.

An address for another application is opened after a question (`calls/handing.blood`), and one that is a script, data or a file never is.

## The panels around the page

- The left panel shows one of `Drawer`: `drawers()` has their order, names and signs. A drawer is made ready only while it shows (`settle_drawer`), so a change of the vault costs nothing for the others: it only marks them (`tell_panels`).
- The panel under the page shows one of `Tray`: the tasks or the broken links. The right one shows one of `Aside`: `asides()` has those that are on. The three panels come back at the next start with the page that they showed.
- What finds the mentions of a note, and what a broken link may have meant, is `focus.linking`, which starts again at each change of the index.
- In a low window the page keeps `LOWEST_PAGE`.
- What was done from a panel is answered to it first (`answer_panels`). What it does not say, the window says.
- A message with a way back holds what it takes (`Press`, `undoing`).
- The versions of a note are over the window. A text that is restored comes to the page as the text of another program does: the page did not write it (`take_restored`).
- A note that starts with a template is made once the text of the template is read (`Making`): the note of a day, a new note, the line of a quick capture. The same way puts a template at the caret, with its properties joined to those of the note.
- The right panel shows one of `Aside`, such as the outline or the assistant, as the left one shows a drawer.
- The outline marks the heading that the reader is under: `Page.place_in_sight` says where that is, on each frame.
- A note that has copies in conflict says so over its page (`panels/history.blood`), until the reader puts it aside.

## The assistant

- `panels/assistant.blood` gives `focus.view.assistant` the settings, the page that shows and the room once per frame, and grants its wishes. The page goes to it once the reader stops writing.
- What it writes goes in the page when the note has one that can be written, on the disk otherwise (`write_said`).
- Its tools change the vault through the desk (`panels/keeping.blood`), so that one task writes the notes and the window hears of each change. Each write waits for the reader.

## The screen readers

`listening.blood` gives `focus.atspi` what the window shows (`Runner.heard`) and the page that has the keyboard or shows (`HeardPage`), once for each turn, and only while somebody listens (`attend`). What a reader does in the page comes back as a message (`Msg.Heard`); what it presses goes to the toolkit.

What a view draws says what it is where it is drawn: `v.stands_as` has the role, the level and the place among the others, `v.describe` the name and what is on, open or chosen now (`ui.CURRENT`).

## Services

`Hands` has one task for each: the desk, the finder, the scribe of the settings, the synchronization (`focus.syncing`), the versions of the notes (`focus.versions`), those of Focus (`focus.updating`), the assistant (`focus.chat`), the errands of the settings (`focus.clerk`), the engagements (`focus.operating`), what leaves and comes in (`focus.transfer`), the projects of SysReptor (`focus.exporting`), the meaning of the passages (`focus.meaning`) and the graphs (`focus.arrange`). Each has a descriptor that wakes the window (`Caller`) and news that `App.update` hears.

- A synchronization that is due waits for the notes (`App.due`), until none is on its way to the disk. What it tells of the vault before is dropped: `App.syncs` counts the vaults it was given and did not begin.
- A task that the settings began is in `App.tasks` until its end is told (`start_task`, `end_task`).
- A new version starts when the window has closed as the reader does it: `Ending.Restarting`, then `focus.updating.restart` at the end of `main`.

## Checks

`check.sh FOCUS POINTER [PICTURES]` uses the window with a real keyboard and a real pointer in private sways, and compares the notes on the disk. Its parts are in `check/` and run several at a time, or alone.

- `check/window.sh` is what each part starts with: the private session, the vault, the home, and the ways to use the window. `is` and `says` look once, `becomes` and `has` wait up to ten seconds for what was written. `with LAYOUT` plugs in a keyboard of that layout and `press KEYS` uses it, `over_x11` has the windows that start after it in Xwayland, for a part that begins with `xwayland=force`.
- `rights.sh` looks at what others could read, `at-rest.sh` counts the frames of a window that nobody uses, and `menus.sh` has every kind of menu and of dialog used without the pointer.
- `crash.sh` ends Focus with a fault and looks at what the next start says of it. `no-screen.sh` starts it without a screen, then takes the screen away while words are not saved.
- `embeds.sh` changes a note while another one shows it. `marking.sh` uses the bar over a selection with the keys and the pointer, in light, dark and Arabic. `fonts.sh` starts with other fonts, and `reading.sh` follows a link and a footnote with the caret of a note that is only read.
- `slides.sh` writes while a panel opens and while the palette leaves: no key is lost.
- `readers.sh` has a screen reader: `listener.py` plays the service of AT-SPI and its registry on a bus of its own, hears the window, reads its tree and presses what is in it. `python3 listener.py SOCKET tree` prints the window that is on a bus.
- `composing.sh` has an input method: `composer.py` composes, chooses and gives up what the part tells it to, and has a window of candidates whose place is read in a picture. What the window says of itself to a method is read too.
- `composing-x11.sh` does it in a window of X11: `ibus.py` is a daemon that speaks the protocol of IBus on a socket of its own, comes late, stops answering and ends. Its address is in the private home, so that the daemon of who runs the check is never found.
- `pdf.sh` has documents that `paper.py` makes up: a link to a page, the keys, words to find and to copy, the palette, the outline, a damaged file, one that is written again, and the place at the next start.
- `accents.sh` has the accents that wait for a letter and the Compose key, on Wayland and on X11: `keyboard.py` is a keyboard with a real layout, where wtype makes one of its own. Xwayland does not take the one of wtype.
- `theme.sh` has a light desktop, then a dark one: `portal.py` plays its settings on a bus of its own.
- `notices.sh` leaves the window while the assistant works: `notifier.py` plays the notices of a desktop. `exam.sh` does so in the last hour of an exam. `choosing.sh` attaches the files that are chosen in the window of the desktop, which is `portal.py`. `languages.sh` opens every panel and every page of the settings in the four languages, and has the window tell what is out of it or covered (`listener.py SOCKET crowd`). `handing.sh` follows addresses that are not of the web.
- What Focus writes on its error output goes to its report (`focus.crash`), unless `FOCUS_KEEP_STDERR` is set: `at-rest.sh` reads it.
- `update.sh` needs programs that look for their versions on this machine: `tools/try-update.sh` builds two of them, and runs it.
