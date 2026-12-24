# focus.crash

The report of a run that an error ended. From a menu, what a program writes on its error output is lost, and the failure of a Blood program is written there and nowhere else.

```blood
let report = focus.crash.Report.begin(data, "Focus $VERSION")   // before all that can fail
if report.last() is .Some(path) { .. }                          // the last run ended on an error: tell of it
report.keep_small()                                             // at each turn of the window
report.close()                                                  // it ended well
```

- `report.blood`: `Report`, the file that a run writes in while it goes on, `running-NUMBER.log` in the folder of the data.
- `gather.blood`: what the runs before left. The last one that an error ended becomes `crash.log`, the others go.
- `head.blood`: the first lines, with the date, the version and the system.

## What it promises

- Only for a window: a capture, or a launch that hands over to another, does not call it.
- Somebody who looks at the error output keeps it: a start from a terminal, also with `2> file`, or with `FOCUS_KEEP_STDERR` set, for a tool that reads it. An error of such a run is on that output, and no news.
- A run that ends well leaves nothing. What it wrote, up to 4 KB, goes to where its error output went before, and so does what `main` says after `close`: a journal of the session has it as before.
- An error is what the runtime of Blood writes when it ends the program: a fault of the processor, an abort (of a library as well), a check or a failure. A run that the reader, the session or the system stopped wrote none, and is no news.
- An error is told once. The report stays until another one takes its place.
- Two windows write in files of their own. A file is held as long as its run goes on, and none that is held is touched; a run that is gone holds nothing.
- The files are for their owner only, no longer than some 256 KB, and no link is followed.
- Focus writes no path, title or word of a note there. What a library writes about its own failure is kept as it is.

## What differs from the Rust version

- A fault of the processor and the abort of a library are in the report. Only what the program itself found wrong was.
- What the run wrote before its end is there as well, such as the errors of the graphics driver.
- Only the last report is kept, where they were added one after the other. Two windows at once have one each while they run.
- With `BLOOD_BACKTRACE=0` in the environment, a fault of the processor writes nothing and is not told.
