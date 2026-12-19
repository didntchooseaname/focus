use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use focus_sync::forge::{self, Forge};
use focus_sync::{Error, Identity, Kept, Options, Remote, Side, Token, blob, restore, sync};

struct Live {
    forge: Forge,
    server: String,
    repository: String,
    token: String,
}

fn live() -> Live {
    let read = |name: &str| {
        std::env::var(name)
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| panic!("{name} is not set"))
    };
    Live {
        forge: Forge::from_id(&read("FOCUS_SYNC_LIVE_FORGE")).expect("github, forgejo or gitea"),
        server: std::env::var("FOCUS_SYNC_LIVE_SERVER").unwrap_or_default(),
        repository: read("FOCUS_SYNC_LIVE_REPOSITORY"),
        token: read("FOCUS_SYNC_LIVE_TOKEN"),
    }
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("focus-sync-live").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn options(device: &str) -> Options {
    Options {
        device: device.into(),
        identity: Some(Identity {
            name: format!("Focus test {device}"),
            email: format!("{device}@test.invalid"),
        }),
        ..Options::default()
    }
}

fn read(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap()
}

fn write(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn count(root: &Path, folder: &str) -> usize {
    std::fs::read_dir(root.join(folder)).map_or(0, |entries| entries.count())
}

#[test]
#[ignore = "creates FOCUS_SYNC_LIVE_REPOSITORY on a real server and pushes to it; delete it after"]
fn two_devices_meet_through_a_real_server() {
    let live = live();
    let checked = forge::check(live.forge, &live.server, &live.repository, &live.token)
        .unwrap_or_else(|error| panic!("check: {error}"));
    eprintln!("connected as {:?}", checked.login);
    let info = match checked.repository {
        Some(info) => info,
        None => forge::create(
            live.forge,
            &live.server,
            &live.repository,
            &live.token,
            checked.login.as_deref(),
        )
        .unwrap_or_else(|error| panic!("create: {error}")),
    };
    assert!(info.private, "a scratch repository is created private");
    let remote = Remote {
        url: live
            .forge
            .clone_url(&live.server, &live.repository)
            .unwrap(),
        token: Some(Token {
            user: live.forge.git_user(checked.login.as_deref()),
            secret: live.token.clone(),
        }),
    };
    let stop = AtomicBool::new(false);
    let alpha = folder("alpha");
    let beta = folder("beta");
    std::fs::write(alpha.join("Plan.md"), "one\ntwo\nthree\n").unwrap();
    let first = sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    assert!(first.pushed);
    let joined = sync(&beta, &remote, &options("beta"), &stop).unwrap();
    assert_eq!(read(&beta, "Plan.md"), "one\ntwo\nthree\n");
    assert!(!joined.pushed);
    std::fs::write(alpha.join("Plan.md"), "one\ntwo by alpha\nthree\n").unwrap();
    std::fs::write(beta.join("Plan.md"), "one\ntwo by beta\nthree\n").unwrap();
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    let met = sync(&beta, &remote, &options("beta"), &stop).unwrap();
    assert_eq!(met.conflicts.len(), 1);
    assert_eq!(met.conflicts[0].kept, Kept::Both);
    let copy = met.conflicts[0].copy.clone().unwrap();
    assert_eq!(
        read(&beta, &copy.to_string_lossy()),
        "one\ntwo by alpha\nthree\n"
    );
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    assert_eq!(read(&alpha, "Plan.md"), "one\ntwo by beta\nthree\n");
    assert_eq!(
        read(&alpha, &copy.to_string_lossy()),
        "one\ntwo by alpha\nthree\n"
    );
    eprintln!("conflict copy: ok");

    write(&alpha, "Ideas.md", "ideas\n");
    write(&beta, "Todo.md", "todo\n");
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    let clean = sync(&beta, &remote, &options("beta"), &stop).unwrap();
    assert!(clean.conflicts.is_empty());
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    assert_eq!(read(&alpha, "Todo.md"), "todo\n");
    assert_eq!(read(&beta, "Ideas.md"), "ideas\n");
    eprintln!("clean merge: ok");

    std::fs::remove_file(alpha.join("Ideas.md")).unwrap();
    write(&beta, "Ideas.md", "ideas, kept by beta\n");
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    sync(&beta, &remote, &options("beta"), &stop).unwrap();
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    assert_eq!(read(&alpha, "Ideas.md"), "ideas, kept by beta\n");
    eprintln!("a change wins over a deletion: ok");

    for n in 0..12 {
        write(
            &alpha,
            &format!("Projects/Note {n}.md"),
            &format!("note {n}\n"),
        );
    }
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    sync(&beta, &remote, &options("beta"), &stop).unwrap();
    assert_eq!(count(&beta, "Projects"), 12);
    std::fs::remove_dir_all(alpha.join("Projects")).unwrap();
    let Err(Error::Deletions(held)) = sync(&alpha, &remote, &options("alpha"), &stop) else {
        panic!("the deletions on alpha were not held back");
    };
    assert_eq!((held.side, held.paths.len()), (Side::Here, 12));
    assert_eq!(restore(&alpha, &held.paths).unwrap().len(), 12);
    assert_eq!(count(&alpha, "Projects"), 12);
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    eprintln!("deletions held back and restored: ok");

    std::fs::remove_dir_all(alpha.join("Projects")).unwrap();
    let Err(Error::Deletions(held)) = sync(&alpha, &remote, &options("alpha"), &stop) else {
        panic!("the deletions on alpha were not held back");
    };
    let mut confirmed = options("alpha");
    confirmed.confirmed.send = held.paths;
    assert!(sync(&alpha, &remote, &confirmed, &stop).unwrap().pushed);
    let Err(Error::Deletions(incoming)) = sync(&beta, &remote, &options("beta"), &stop) else {
        panic!("the deletions from the server were not held back on beta");
    };
    assert_eq!(incoming.side, Side::Server);
    assert_eq!(incoming.device.as_deref(), Some("alpha"));
    assert_eq!(count(&beta, "Projects"), 12);
    let mut keep = options("beta");
    keep.confirmed.keep = incoming.paths;
    let kept = sync(&beta, &remote, &keep, &stop).unwrap();
    assert_eq!(kept.kept.len(), 12);
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    assert_eq!(count(&alpha, "Projects"), 12);
    eprintln!("deletions from another device held back and kept: ok");

    let before = read(&beta, "Plan.md");
    write(&alpha, "Plan.md", "one\ntwo, final\nthree\n");
    sync(&alpha, &remote, &options("alpha"), &stop).unwrap();
    let received = sync(&beta, &remote, &options("beta"), &stop).unwrap();
    let replaced = received
        .replaced
        .iter()
        .find(|r| r.path == Path::new("Plan.md"))
        .expect("the replaced version of Plan.md is reported");
    assert_eq!(
        String::from_utf8(blob(&beta, &replaced.blob).unwrap()).unwrap(),
        before
    );
    eprintln!("replaced versions reported: ok");

    for root in [&alpha, &beta] {
        let config = std::fs::read_to_string(root.join(".git/config")).unwrap();
        assert!(!config.contains(&live.token), "the token is never written");
    }
    let after = forge::check(live.forge, &live.server, &live.repository, &live.token).unwrap();
    assert!(after.repository.is_some_and(|r| r.private));
    eprintln!("token never written, repository still private: ok");
}
