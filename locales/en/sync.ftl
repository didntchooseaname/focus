sync-error-git-missing = Git was not found. Install git, or set FOCUS_GIT to its path.
sync-error-inside = The vault is inside the git repository { $path }. Sync needs a vault that is its own repository, or a folder outside any repository.
sync-error-unfinished = A git { $kind } was left unfinished in the vault. Finish it or abort it with git, then sync again.
sync-error-busy = Another git command is working in the vault. Sync tries again soon.
sync-error-detached = The vault is not on a branch. Check out { $branch } with git, then sync again.
sync-error-branch = The vault is on the branch { $current } and sync uses { $wanted }. Change the branch in Settings, or check out { $wanted }.
sync-error-auth = The server refused the credentials. Check the token in Settings, Sync.
sync-error-not-a-token = What is kept as the access token is not one: a token has no spaces and no special letters. Nothing was sent. Check the token in Settings, Sync.
sync-error-not-found = The repository { $repository } was not found, or the token cannot see it.
sync-error-network = The server could not be reached: { $detail }
sync-error-remote-ahead = The server has changes this device does not have, and the direction is Send only.
sync-error-push = The server refused the changes: { $detail }
sync-error-changed = A note changed while the sync brought in the server version. Nothing was lost; sync tries again soon.
sync-error-stopped = The sync was stopped.
sync-error-git = Git failed at { $step }: { $detail }
sync-error-io = { $path }: { $detail }
sync-error-incomplete = Sync is not set up. Fill in the service, the server and the repository in Settings, Sync.
sync-notice-conflicts = { $count ->
        [one] A note changed here and on another device. Your text stays in the note; the other version is in a copy next to it.
       *[other] { $count } notes changed here and on another device. Your text stays in each note; the other versions are in copies next to them.
    }
sync-notice-review = Review
sync-notice-too-large = { $count ->
        [one] 1 file is larger than { $limit } and stays on this device.
       *[other] { $count } files are larger than { $limit } and stay on this device.
    }
sync-notice-started = The vault is now a git repository, synced with the server.
sync-notice-failed = Sync failed. { $detail }
sync-status-running = Syncing
sync-status-conflicts = { $count ->
        [one] 1 conflict
       *[other] { $count } conflicts
    }
sync-status-conflicts-tip = The text of this device stayed in the note, and the other one is in a copy beside it. Compare them, keep what you want, then delete the copy.
sync-status-failed = Sync failed
sync-status-failed-tip = { $time }. { $detail }
sync-status-done = Synced
sync-status-done-tip = Last sync { $time }. Files sent: { $sent }. Received: { $received }.
sync-status-idle = Sync
sync-status-idle-tip = Not synced yet on this device.
sync-answer-send = Delete them on the server too
sync-answer-restore = Bring them back
sync-answer-apply = Delete them here too
sync-answer-keep = Keep them
sync-question-more = { $count } more
sync-question-here = { $count ->
        [one] 1 file was deleted on this device ({ $names }). The sync holds the deletion until you choose.
       *[other] { $count } files were deleted on this device ({ $names }). The sync holds the deletions until you choose.
    }
sync-question-server = { $count ->
        [one] { $device } deleted 1 file on the server ({ $names }). It stays on this device until you choose.
       *[other] { $device } deleted { $count } files on the server ({ $names }). They stay on this device until you choose.
    }
sync-question-server-unknown = { $count ->
        [one] Another device deleted 1 file on the server ({ $names }). It stays on this device until you choose.
       *[other] Another device deleted { $count } files on the server ({ $names }). They stay on this device until you choose.
    }
sync-notice-kept = { $count ->
        [one] 1 file deleted on another device was kept here and sent back to the server.
       *[other] { $count } files deleted on another device were kept here and sent back to the server.
    }
sync-notice-recovered = A sync that was cut off earlier has been finished. Nothing was lost.
sync-notice-restored = { $count ->
        [one] 1 deleted file is back.
       *[other] { $count } deleted files are back.
    }
sync-notice-restore-failed = The files could not be brought back: { $detail }
sync-status-question = Deletions to confirm
