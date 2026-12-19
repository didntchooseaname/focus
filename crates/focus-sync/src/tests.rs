use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use focus_history::{CopyOrigin, conflict_copy};

use crate::forge::{self, ApiError, Forge};
use crate::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("focus-sync-tests").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("LC_ALL", "C")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

struct Place {
    root: PathBuf,
    remote: Remote,
}

fn server(dir: &Path) -> Remote {
    let bare = dir.join("server.git");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    Remote {
        url: bare.display().to_string(),
        token: None,
    }
}

fn device(dir: &Path, name: &str, remote: &Remote) -> Place {
    let root = dir.join(name);
    std::fs::create_dir_all(&root).unwrap();
    Place {
        root,
        remote: remote.clone(),
    }
}

fn options(name: &str) -> Options {
    Options {
        device: name.to_string(),
        identity: Some(Identity {
            name: name.to_string(),
            email: format!("{name}@test.invalid"),
        }),
        ..Options::default()
    }
}

impl Place {
    fn write(&self, path: &str, text: &str) {
        let file = self.root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn read(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.root.join(path)).ok()
    }

    fn remove(&self, path: &str) {
        std::fs::remove_file(self.root.join(path)).unwrap();
    }

    fn sync_with(&self, options: &Options) -> Result<Report> {
        sync(&self.root, &self.remote, options, &AtomicBool::new(false))
    }

    fn sync(&self) -> Report {
        let name = self
            .root
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        self.sync_with(&options(&name))
            .unwrap_or_else(|error| panic!("sync of {name}: {error}"))
    }

    fn files(&self) -> Vec<String> {
        let mut out = Vec::new();
        fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.file_name().is_some_and(|n| n == ".git") {
                    continue;
                }
                if path.is_dir() {
                    walk(&path, base, out);
                } else {
                    out.push(
                        path.strip_prefix(base)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }
        walk(&self.root, &self.root, &mut out);
        out.sort();
        out
    }
}

fn paths(list: &[PathBuf]) -> Vec<String> {
    list.iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect()
}

const NOTE: &str = "# Plan\n\none\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\nten\n";

#[test]
fn a_vault_without_git_is_sent_to_an_empty_repository() {
    let dir = scratch("first");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.write("Folder/Ideas.md", "ideas\n");
    let report = alpha.sync();
    assert!(report.started_repository);
    assert!(report.pushed);
    assert_eq!(paths(&report.sent), ["Folder/Ideas.md", "Plan.md"]);
    let bare = Path::new(&remote.url);
    assert_eq!(
        git(bare, &["ls-tree", "-r", "--name-only", "main"]),
        "Folder/Ideas.md\nPlan.md"
    );
    let message = git(bare, &["log", "-1", "--format=%s%n%b", "main"]);
    assert!(message.starts_with("Sync from alpha"), "{message}");
    assert!(message.contains("Focus-Device: alpha"), "{message}");
    let again = alpha.sync();
    assert!(!again.pushed && again.sent.is_empty() && again.received.is_empty());
    assert_eq!(
        git(
            &alpha.root,
            &["rev-parse", "--abbrev-ref", "main@{upstream}"]
        ),
        "origin/main"
    );
}

#[test]
fn an_empty_folder_receives_the_notes_of_the_repository() {
    let dir = scratch("join");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    let report = beta.sync();
    assert_eq!(paths(&report.received), ["Plan.md"]);
    assert!(!report.pushed);
    assert_eq!(beta.read("Plan.md").as_deref(), Some(NOTE));
    assert_eq!(
        git(&beta.root, &["rev-parse", "HEAD"]),
        git(&alpha.root, &["rev-parse", "HEAD"])
    );
}

#[test]
fn changes_in_different_places_merge_without_a_copy() {
    let dir = scratch("merge");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    alpha.write("Plan.md", &NOTE.replace("one\n", "one, from alpha\n"));
    alpha.write("Alpha.md", "a\n");
    beta.write("Plan.md", &NOTE.replace("ten\n", "ten, from beta\n"));
    beta.write("Beta.md", "b\n");
    alpha.sync();
    let report = beta.sync();
    assert!(report.conflicts.is_empty(), "{:?}", report.conflicts);
    assert!(report.pushed);
    assert_eq!(paths(&report.received), ["Alpha.md", "Plan.md"]);
    alpha.sync();
    let both = NOTE
        .replace("one\n", "one, from alpha\n")
        .replace("ten\n", "ten, from beta\n");
    assert_eq!(alpha.read("Plan.md").as_deref(), Some(both.as_str()));
    assert_eq!(beta.read("Plan.md").as_deref(), Some(both.as_str()));
    assert_eq!(alpha.files(), ["Alpha.md", "Beta.md", "Plan.md"]);
    assert_eq!(alpha.files(), beta.files());
}

#[test]
fn the_same_lines_changed_on_two_devices_keep_both_texts() {
    let dir = scratch("conflict");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Notes/Plan.md", NOTE);
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    alpha.write("Notes/Plan.md", &NOTE.replace("five\n", "five by alpha\n"));
    beta.write("Notes/Plan.md", &NOTE.replace("five\n", "five by beta\n"));
    alpha.sync();
    let report = beta.sync();
    assert_eq!(report.conflicts.len(), 1);
    let conflict = &report.conflicts[0];
    assert_eq!(conflict.path, PathBuf::from("Notes/Plan.md"));
    assert_eq!(conflict.kept, Kept::Both);
    let copy = conflict.copy.clone().expect("a copy");
    assert_eq!(copy.parent(), Some(Path::new("Notes")));
    let name = copy.file_name().unwrap().to_string_lossy().into_owned();
    let parsed = conflict_copy(&name).unwrap_or_else(|| panic!("{name} not recognized"));
    assert_eq!(parsed.original, "Plan.md");
    assert_eq!(parsed.origin, CopyOrigin::FocusSync);
    assert_eq!(parsed.device.as_deref(), Some("alpha"));
    assert_eq!(
        beta.read("Notes/Plan.md").as_deref(),
        Some(NOTE.replace("five\n", "five by beta\n").as_str())
    );
    let copy_text = std::fs::read_to_string(beta.root.join(&copy)).unwrap();
    assert_eq!(copy_text, NOTE.replace("five\n", "five by alpha\n"));
    assert!(!copy_text.contains("<<<<<<<"));
    assert!(report.pushed);
    let message = git(&beta.root, &["log", "-1", "--format=%B"]);
    assert!(message.contains("Changed on both sides"), "{message}");
    let after = alpha.sync();
    assert!(after.conflicts.is_empty());
    assert_eq!(alpha.files(), beta.files());
    assert_eq!(alpha.read("Notes/Plan.md"), beta.read("Notes/Plan.md"));
    assert_eq!(git(&alpha.root, &["status", "--porcelain"]), "");
}

#[test]
fn a_note_changed_on_one_side_and_deleted_on_the_other_stays() {
    let dir = scratch("delete");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.write("Other.md", "other\n");
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    alpha.remove("Plan.md");
    beta.write("Plan.md", &NOTE.replace("two\n", "two, kept\n"));
    beta.remove("Other.md");
    alpha.write("Other.md", "other, changed\n");
    alpha.sync();
    let report = beta.sync();
    let mut kept: Vec<(String, Kept)> = report
        .conflicts
        .iter()
        .map(|c| (c.path.to_string_lossy().into_owned(), c.kept))
        .collect();
    kept.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        kept,
        [
            ("Other.md".to_string(), Kept::Remote),
            ("Plan.md".to_string(), Kept::Local)
        ]
    );
    assert_eq!(beta.read("Other.md").as_deref(), Some("other, changed\n"));
    assert!(beta.read("Plan.md").unwrap().contains("two, kept"));
    alpha.sync();
    assert_eq!(alpha.files(), ["Other.md", "Plan.md"]);
}

#[test]
fn a_chosen_side_wins_without_a_copy() {
    for (resolution, expected) in [
        (Resolution::KeepLocal, "five by beta\n"),
        (Resolution::KeepRemote, "five by alpha\n"),
    ] {
        let dir = scratch(&format!("side-{resolution:?}"));
        let remote = server(&dir);
        let alpha = device(&dir, "alpha", &remote);
        alpha.write("Plan.md", NOTE);
        alpha.sync();
        let beta = device(&dir, "beta", &remote);
        beta.sync();
        alpha.write("Plan.md", &NOTE.replace("five\n", "five by alpha\n"));
        beta.write("Plan.md", &NOTE.replace("five\n", "five by beta\n"));
        alpha.sync();
        let report = beta
            .sync_with(&Options {
                resolution,
                ..options("beta")
            })
            .unwrap();
        assert_eq!(report.conflicts.len(), 1);
        assert_eq!(report.conflicts[0].copy, None);
        assert_eq!(beta.files(), ["Plan.md"]);
        assert!(
            beta.read("Plan.md").unwrap().contains(expected),
            "{resolution:?}"
        );
    }
}

#[test]
fn unrelated_folders_merge_and_keep_both_versions_of_a_shared_name() {
    let dir = scratch("unrelated");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", "alpha plan\n");
    alpha.write("Alpha.md", "a\n");
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.write("Plan.md", "beta plan\n");
    beta.write("Beta.md", "b\n");
    let report = beta.sync();
    assert_eq!(report.conflicts.len(), 1);
    assert_eq!(beta.read("Plan.md").as_deref(), Some("beta plan\n"));
    let copy = report.conflicts[0].copy.clone().unwrap();
    assert_eq!(
        std::fs::read_to_string(beta.root.join(copy)).unwrap(),
        "alpha plan\n"
    );
    alpha.sync();
    assert_eq!(alpha.files(), beta.files());
    assert_eq!(alpha.files().len(), 4);
}

#[test]
fn files_over_the_limit_stay_on_the_device() {
    let dir = scratch("large");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.write("assets/video.bin", &"x".repeat(2000));
    let report = alpha
        .sync_with(&Options {
            max_file_bytes: 1000,
            ..options("alpha")
        })
        .unwrap();
    assert_eq!(
        report.too_large,
        vec![(PathBuf::from("assets/video.bin"), 2000)]
    );
    assert_eq!(paths(&report.sent), ["Plan.md"]);
    let bare = Path::new(&remote.url);
    assert_eq!(
        git(bare, &["ls-tree", "-r", "--name-only", "main"]),
        "Plan.md"
    );
}

#[test]
fn a_receiving_device_never_sends_and_a_sending_one_stops_on_news() {
    let dir = scratch("directions");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.write("Local.md", "local\n");
    let report = beta
        .sync_with(&Options {
            direction: Direction::ReceiveOnly,
            ..options("beta")
        })
        .unwrap();
    assert!(!report.pushed);
    assert_eq!(beta.read("Plan.md").as_deref(), Some(NOTE));
    let bare = Path::new(&remote.url);
    assert_eq!(
        git(bare, &["ls-tree", "-r", "--name-only", "main"]),
        "Plan.md"
    );
    alpha.write("Plan.md", "changed\n");
    alpha.sync();
    let gamma = device(&dir, "gamma", &remote);
    gamma.sync();
    alpha.write("Plan.md", "changed again\n");
    alpha.sync();
    gamma.write("Gamma.md", "g\n");
    let refused = gamma.sync_with(&Options {
        direction: Direction::SendOnly,
        ..options("gamma")
    });
    assert!(matches!(refused, Err(Error::RemoteAhead)), "{refused:?}");
}

#[test]
fn an_unfinished_merge_another_branch_and_an_outer_repository_stop_the_sync() {
    let dir = scratch("states");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    let head = git(&alpha.root, &["rev-parse", "HEAD"]);
    std::fs::write(alpha.root.join(".git/MERGE_HEAD"), format!("{head}\n")).unwrap();
    let result = alpha.sync_with(&options("alpha"));
    assert!(
        matches!(result, Err(Error::Unfinished("merge"))),
        "{result:?}"
    );
    std::fs::remove_file(alpha.root.join(".git/MERGE_HEAD")).unwrap();
    git(&alpha.root, &["checkout", "-q", "-b", "draft"]);
    let result = alpha.sync_with(&options("alpha"));
    assert!(
        matches!(&result, Err(Error::OtherBranch { current, .. }) if current == "draft"),
        "{result:?}"
    );
    let inner = device(&alpha.root, "inner", &remote);
    inner.write("Note.md", "x\n");
    let result = inner.sync_with(&options("inner"));
    assert!(
        matches!(result, Err(Error::InsideRepository(_))),
        "{result:?}"
    );
}

#[test]
fn a_missing_repository_is_named() {
    let dir = scratch("missing");
    let alpha = device(
        &dir,
        "alpha",
        &Remote {
            url: dir.join("nowhere.git").display().to_string(),
            token: None,
        },
    );
    alpha.write("Plan.md", NOTE);
    let result = alpha.sync_with(&options("alpha"));
    assert!(matches!(result, Err(Error::NotFound(_))), "{result:?}");
}

#[test]
fn left_out_patterns_are_one_block_replaced_in_place() {
    let dir = scratch("exclude");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write(".obsidian/workspace.json", "{}");
    alpha.write(".obsidian/app.json", "{}");
    alpha.write("Plan.md", NOTE);
    let mut chosen = options("alpha");
    chosen.leave_out = vec![".obsidian/workspace.json".into()];
    let report = alpha.sync_with(&chosen).unwrap();
    assert_eq!(paths(&report.sent), [".obsidian/app.json", "Plan.md"]);
    let exclude = alpha.root.join(".git/info/exclude");
    let mut text = std::fs::read_to_string(&exclude).unwrap();
    text.push_str("mine\n");
    std::fs::write(&exclude, text).unwrap();
    chosen.leave_out = vec!["*.tmp".into(), "cache/".into()];
    alpha.sync_with(&chosen).unwrap();
    let text = std::fs::read_to_string(&exclude).unwrap();
    assert_eq!(text.matches("# focus sync: begin").count(), 1);
    assert!(text.contains("*.tmp\ncache/\n"));
    assert!(!text.contains("workspace.json"));
    assert!(text.contains("mine\n"));
    chosen.leave_out.clear();
    alpha.sync_with(&chosen).unwrap();
    assert!(
        !std::fs::read_to_string(&exclude)
            .unwrap()
            .contains("focus sync")
    );
}

#[test]
fn the_token_is_sent_as_a_header_for_its_own_server_only() {
    let remote = Remote {
        url: "https://forge.example.org/me/notes.git".into(),
        token: Some(Token {
            user: "me".into(),
            secret: "s3cret".into(),
        }),
    };
    let settings = crate::engine::settings(&remote);
    assert!(settings.contains(&(
        "http.https://forge.example.org/.extraHeader".to_string(),
        "Authorization: Basic bWU6czNjcmV0".to_string()
    )));
    assert!(settings.contains(&(
        "credential.https://forge.example.org/.helper".to_string(),
        String::new()
    )));
    assert!(!format!("{remote:?}").contains("s3cret"));
    let ssh = Remote {
        url: "git@forge.example.org:me/notes.git".into(),
        ..remote
    };
    assert!(
        crate::engine::settings(&ssh)
            .iter()
            .all(|(_, value)| !value.contains("Basic"))
    );
    assert_eq!(crate::git::basic("user", "pass"), "dXNlcjpwYXNz");
    assert_eq!(crate::git::basic("a", ""), "YTo=");
    assert_eq!(crate::git::basic("ab", "c"), "YWI6Yw==");
}

#[test]
fn copy_names_carry_a_clean_device_and_are_recognized() {
    assert_eq!(
        copy_name("Plan.md", Some("lap/top (2)"), "20261218193000"),
        "Plan (Sync conflict lap top 2 20261218193000).md"
    );
    assert_eq!(
        copy_name("README", None, "20261218193000"),
        "README (Sync conflict 20261218193000)"
    );
    assert_eq!(
        copy_name("photo.final.png", Some("phone"), "20261218193000"),
        "photo.final (Sync conflict phone 20261218193000).png"
    );
    for name in [
        copy_name("Plan.md", Some("laptop"), "20261218193000"),
        copy_name("Plan.md", None, "20261218193000"),
        copy_name("Plan.md", Some("Pixel 8 Pro"), "20261218193000"),
    ] {
        let parsed = conflict_copy(&name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(parsed.original, "Plan.md", "{name}");
        assert_eq!(parsed.origin, CopyOrigin::FocusSync);
    }
    assert!(!device_name().is_empty());
}

#[test]
fn repository_addresses_are_read_and_written() {
    assert_eq!(
        forge::repository_parts(" me/notes.git "),
        Some(("me".into(), "notes".into()))
    );
    assert_eq!(
        forge::repository_parts("https://forge.example.org/me/notes"),
        Some(("me".into(), "notes".into()))
    );
    assert_eq!(forge::repository_parts("notes"), None);
    assert_eq!(forge::repository_parts("me/no tes"), None);
    assert_eq!(forge::repository_parts("../notes"), None);
    assert_eq!(
        forge::server_address("https://forge.example.org/"),
        Some("https://forge.example.org".into())
    );
    assert_eq!(forge::server_address("http://forge.example.org"), None);
    assert_eq!(
        forge::server_address("http://127.0.0.1:3000"),
        Some("http://127.0.0.1:3000".into())
    );
    assert_eq!(forge::server_address("forge.example.org"), None);
    assert_eq!(
        forge::server_address("https://user@forge.example.org"),
        None
    );
    assert_eq!(
        Forge::GitHub.clone_url("", "me/notes").as_deref(),
        Some("https://github.com/me/notes.git")
    );
    assert_eq!(
        Forge::Forgejo
            .clone_url("https://forge.example.org/git", "me/notes")
            .as_deref(),
        Some("https://forge.example.org/git/me/notes.git")
    );
    assert_eq!(
        Forge::Other
            .clone_url("", "git@host:me/notes.git")
            .as_deref(),
        Some("git@host:me/notes.git")
    );
    assert_eq!(
        Forge::Gitea
            .token_page("https://forge.example.org")
            .as_deref(),
        Some("https://forge.example.org/user/settings/applications")
    );
    assert_eq!(Forge::GitHub.git_user(Some("me")), "x-access-token");
    assert_eq!(Forge::Forgejo.git_user(Some("me")), "me");
    assert_eq!(Forge::Forgejo.git_user(None), "oauth2");
    for forge in Forge::ALL {
        assert_eq!(Forge::from_id(forge.id()), Some(forge));
    }
}

#[test]
fn origins_name_their_service() {
    let found = |url: &str| forge::detect(url).unwrap_or_else(|| panic!("{url}"));
    let github = found("git@github.com:me/notes.git");
    assert_eq!(github.forge, Some(Forge::GitHub));
    assert_eq!(github.repository, "me/notes");
    let https = found("https://forge.example.org/me/notes.git");
    assert_eq!(https.forge, None);
    assert_eq!(https.server, "https://forge.example.org");
    assert_eq!(https.repository, "me/notes");
    let nested = found("https://forge.example.org/git/me/notes");
    assert_eq!(nested.server, "https://forge.example.org/git");
    let ssh = found("ssh://git@codeberg.org:22/me/notes.git");
    assert_eq!(ssh.forge, Some(Forge::Forgejo));
    assert_eq!(ssh.server, "https://codeberg.org");
    assert_eq!(forge::detect("/home/me/notes"), None);
}

struct Served {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

fn serve(replies: Vec<(u16, &'static str)>) -> (String, Arc<Mutex<Vec<Served>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for (status, body) in replies {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut raw = Vec::new();
            let mut byte = [0u8; 1];
            while !raw.ends_with(b"\r\n\r\n") && stream.read(&mut byte).unwrap_or(0) == 1 {
                raw.push(byte[0]);
            }
            let head = String::from_utf8_lossy(&raw).into_owned();
            let mut lines = head.lines();
            let first: Vec<String> = lines
                .next()
                .unwrap_or_default()
                .split(' ')
                .map(str::to_string)
                .collect();
            let headers: Vec<(String, String)> = lines
                .filter_map(|l| l.split_once(':'))
                .map(|(n, v)| (n.trim().to_lowercase(), v.trim().to_string()))
                .collect();
            let length: usize = headers
                .iter()
                .find(|(n, _)| n == "content-length")
                .and_then(|(_, v)| v.parse().ok())
                .unwrap_or(0);
            let mut request_body = vec![0u8; length];
            let _ = stream.read_exact(&mut request_body);
            log.lock().unwrap().push(Served {
                method: first.first().cloned().unwrap_or_default(),
                path: first.get(1).cloned().unwrap_or_default(),
                headers,
                body: String::from_utf8_lossy(&request_body).into_owned(),
            });
            let reply = format!(
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (address, seen)
}

#[test]
fn a_forgejo_token_and_repository_are_checked_and_created() {
    let (address, seen) = serve(vec![
        (200, r#"{"login":"me"}"#),
        (
            200,
            r#"{"full_name":"me/notes","private":true,"default_branch":"main","empty":false,"permissions":{"push":true}}"#,
        ),
    ]);
    let check = forge::check(Forge::Forgejo, &address, "me/notes", "abc").unwrap();
    assert_eq!(check.login.as_deref(), Some("me"));
    let repository = check.repository.unwrap();
    assert!(repository.private);
    assert_eq!(repository.default_branch.as_deref(), Some("main"));
    assert_eq!(repository.can_push, Some(true));
    {
        let seen = seen.lock().unwrap();
        assert_eq!(seen[0].path, "/api/v1/user");
        assert_eq!(seen[1].path, "/api/v1/repos/me/notes");
        assert!(
            seen[0]
                .headers
                .contains(&("authorization".into(), "token abc".into()))
        );
    }

    let (address, seen) = serve(vec![
        (
            403,
            r#"{"message":"token does not have at least one of required scope(s): [read:user]"}"#,
        ),
        (404, r#"{"message":"not found"}"#),
        (201, r#"{"full_name":"team/notes","private":true}"#),
    ]);
    let check = forge::check(Forge::Gitea, &address, "team/notes", "abc").unwrap();
    assert_eq!(
        check,
        forge::Check {
            login: None,
            repository: None
        }
    );
    let created = forge::create(Forge::Gitea, &address, "team/notes", "abc", Some("me")).unwrap();
    assert_eq!(created.full_name, "team/notes");
    let seen = seen.lock().unwrap();
    assert_eq!(seen[2].method, "POST");
    assert_eq!(seen[2].path, "/api/v1/orgs/team/repos");
    let body: serde_json::Value = serde_json::from_str(&seen[2].body).unwrap();
    assert_eq!(body["name"], "notes");
    assert_eq!(body["private"], true);
}

#[test]
fn a_refused_token_is_told_apart_from_a_missing_server() {
    let (address, _) = serve(vec![(401, r#"{"message":"bad credentials"}"#)]);
    assert_eq!(
        forge::check(Forge::Forgejo, &address, "me/notes", "bad"),
        Err(ApiError::Unauthorized)
    );
    assert_eq!(
        forge::check(Forge::Forgejo, "http://example.org", "me/notes", "x"),
        Err(ApiError::BadServer)
    );
    assert_eq!(
        forge::check(Forge::Forgejo, "https://example.org", "notes", "x"),
        Err(ApiError::BadRepository)
    );
    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    assert!(matches!(
        forge::check(Forge::Forgejo, &address, "me/notes", "x"),
        Err(ApiError::Network(_))
    ));
}

#[test]
fn inspection_describes_the_repository_of_a_vault() {
    let dir = scratch("inspect");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    assert!(inspect(&alpha.root).git.is_some());
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    alpha.write("New.md", "new\n");
    let found = inspect(&alpha.root).repository.unwrap();
    assert!(!found.inside);
    assert_eq!(found.branch.as_deref(), Some("main"));
    assert_eq!(found.origin.as_deref(), Some(remote.url.as_str()));
    assert_eq!(found.changes, 1);
    assert!(!found.unborn);
    assert_eq!(found.unfinished, None);
}

#[test]
fn a_probe_lists_the_branches_or_names_the_failure() {
    let dir = scratch("probe");
    let remote = server(&dir);
    assert_eq!(probe(&remote).unwrap(), Vec::<String>::new());
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    assert_eq!(probe(&remote).unwrap(), ["main"]);
    let missing = Remote {
        url: dir.join("nowhere.git").display().to_string(),
        token: None,
    };
    assert!(matches!(probe(&missing), Err(Error::NotFound(_))));
}

#[test]
fn a_change_wins_over_a_deletion_whatever_side_is_chosen() {
    for resolution in [
        Resolution::KeepBoth,
        Resolution::KeepLocal,
        Resolution::KeepRemote,
    ] {
        let dir = scratch(&format!("change-wins-{resolution:?}"));
        let remote = server(&dir);
        let alpha = device(&dir, "alpha", &remote);
        alpha.write("Plan.md", NOTE);
        alpha.write("Other.md", "other\n");
        alpha.sync();
        let beta = device(&dir, "beta", &remote);
        beta.sync();
        alpha.remove("Plan.md");
        alpha.write("Other.md", "other, changed\n");
        beta.write("Plan.md", &NOTE.replace("two\n", "two, kept\n"));
        beta.remove("Other.md");
        alpha.sync();
        beta.sync_with(&Options {
            resolution,
            ..options("beta")
        })
        .unwrap();
        assert!(
            beta.read("Plan.md").unwrap().contains("two, kept"),
            "{resolution:?}"
        );
        assert_eq!(
            beta.read("Other.md").as_deref(),
            Some("other, changed\n"),
            "{resolution:?}"
        );
    }
}

fn many(place: &Place, folder: &str, count: usize) -> Vec<String> {
    (0..count)
        .map(|n| {
            let path = format!("{folder}/Note {n}.md");
            place.write(&path, &format!("note {n}\n"));
            path
        })
        .collect()
}

fn listed(paths: &[String]) -> Vec<PathBuf> {
    paths.iter().map(PathBuf::from).collect()
}

#[test]
fn many_deletions_here_wait_for_a_confirmation_or_come_back() {
    let dir = scratch("guard-here");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    let notes = many(&alpha, "Projects", 12);
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    std::fs::remove_dir_all(alpha.root.join("Projects")).unwrap();
    alpha.write("Plan.md", &NOTE.replace("one\n", "one, edited\n"));
    let before = git(&dir.join("server.git"), &["rev-parse", "main"]);
    let Err(Error::Deletions(deletions)) = alpha.sync_with(&options("alpha")) else {
        panic!("the deletions were not held back");
    };
    assert_eq!(deletions.side, Side::Here);
    let mut held = paths(&deletions.paths);
    held.sort();
    let mut expected = notes.clone();
    expected.sort();
    assert_eq!(held, expected);
    assert_eq!(git(&dir.join("server.git"), &["rev-parse", "main"]), before);
    let back = restore(&alpha.root, &deletions.paths).unwrap();
    assert_eq!(back.len(), 12);
    assert_eq!(
        alpha.read("Projects/Note 3.md").as_deref(),
        Some("note 3\n")
    );
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    assert_eq!(beta.files().len(), 13);
    assert!(beta.read("Plan.md").unwrap().contains("one, edited"));
    std::fs::remove_dir_all(alpha.root.join("Projects")).unwrap();
    let Err(Error::Deletions(deletions)) = alpha.sync_with(&options("alpha")) else {
        panic!("the deletions were not held back");
    };
    let mut confirmed = options("alpha");
    confirmed.confirmed.send = deletions.paths;
    alpha.sync_with(&confirmed).unwrap();
    let mut confirmed = options("beta");
    confirmed.confirmed.apply = listed(&notes);
    beta.sync_with(&confirmed).unwrap();
    assert_eq!(beta.files(), ["Plan.md"]);
}

#[test]
fn a_renamed_folder_is_not_a_deletion() {
    let dir = scratch("guard-rename");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    many(&alpha, "Projects", 15);
    alpha.sync();
    std::fs::rename(alpha.root.join("Projects"), alpha.root.join("Archive")).unwrap();
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    assert_eq!(beta.files().len(), 15);
    assert!(beta.files().iter().all(|f| f.starts_with("Archive/")));
}

#[test]
fn many_deletions_from_the_server_wait_and_can_be_kept() {
    let dir = scratch("guard-server");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    let notes = many(&alpha, "Projects", 12);
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    std::fs::remove_dir_all(alpha.root.join("Projects")).unwrap();
    let mut confirmed = options("alpha");
    confirmed.confirmed.send = listed(&notes);
    alpha.sync_with(&confirmed).unwrap();
    beta.write("Projects/Note 0.md", "note 0, edited on beta\n");
    beta.write("Idea.md", "idea\n");
    let Err(Error::Deletions(deletions)) = beta.sync_with(&options("beta")) else {
        panic!("the deletions from the server were not held back");
    };
    assert_eq!(deletions.side, Side::Server);
    assert_eq!(deletions.device.as_deref(), Some("alpha"));
    assert_eq!(
        deletions.paths.len(),
        11,
        "the note edited on beta stays anyway"
    );
    assert!(
        !deletions
            .paths
            .contains(&PathBuf::from("Projects/Note 0.md"))
    );
    assert_eq!(beta.files().len(), 13);
    let mut keep = options("beta");
    keep.confirmed.keep = deletions.paths;
    let report = beta.sync_with(&keep).unwrap();
    assert_eq!(report.kept.len(), 11);
    assert_eq!(beta.files().len(), 13);
    assert_eq!(
        beta.read("Projects/Note 0.md").as_deref(),
        Some("note 0, edited on beta\n")
    );
    alpha.sync();
    assert_eq!(alpha.files().len(), 13);
    assert_eq!(alpha.read("Idea.md").as_deref(), Some("idea\n"));
}

#[test]
fn a_few_deletions_pass_and_the_limit_can_be_lifted() {
    let dir = scratch("guard-few");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    let notes = many(&alpha, "Projects", 12);
    alpha.sync();
    for path in &notes[..3] {
        alpha.remove(path);
    }
    alpha.sync();
    for path in &notes[3..] {
        alpha.remove(path);
    }
    let unguarded = Options {
        deletion_limit: None,
        ..options("alpha")
    };
    alpha.sync_with(&unguarded).unwrap();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    assert!(beta.files().is_empty());
}

#[test]
fn local_versions_the_sync_replaces_are_reported_with_their_content() {
    let dir = scratch("replaced");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.write("Old.md", "old\n");
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    alpha.write("Plan.md", &NOTE.replace("ten\n", "ten, by alpha\n"));
    alpha.remove("Old.md");
    alpha.write("New.md", "new\n");
    alpha.sync();
    let report = beta.sync();
    let mut replaced: Vec<(String, String)> = report
        .replaced
        .iter()
        .map(|r| {
            (
                r.path.to_string_lossy().into_owned(),
                String::from_utf8(blob(&beta.root, &r.blob).unwrap()).unwrap(),
            )
        })
        .collect();
    replaced.sort();
    assert_eq!(
        replaced,
        [
            ("Old.md".to_string(), "old\n".to_string()),
            ("Plan.md".to_string(), NOTE.to_string())
        ]
    );
    beta.write("Plan.md", &NOTE.replace("one\n", "one, by beta\n"));
    alpha.write("Plan.md", &NOTE.replace("one\n", "one, by alpha\n"));
    alpha.sync();
    let report = beta
        .sync_with(&Options {
            resolution: Resolution::KeepLocal,
            ..options("beta")
        })
        .unwrap();
    let dropped = report
        .replaced
        .iter()
        .find(|r| r.path == Path::new("Plan.md"))
        .expect("the version of alpha is reported");
    let text = String::from_utf8(blob(&beta.root, &dropped.blob).unwrap()).unwrap();
    assert!(text.contains("one, by alpha"));
}

#[test]
fn a_merge_of_focus_left_unfinished_is_finished_without_loss() {
    let dir = scratch("interrupted");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    alpha.write("Plan.md", &NOTE.replace("five\n", "five by alpha\n"));
    alpha.sync();
    beta.write("Plan.md", &NOTE.replace("five\n", "five by beta\n"));
    git(&beta.root, &["add", "-A"]);
    git(
        &beta.root,
        &[
            "-c",
            "user.name=beta",
            "-c",
            "user.email=beta@test.invalid",
            "commit",
            "-q",
            "-m",
            "local",
        ],
    );
    git(
        &beta.root,
        &[
            "fetch",
            "-q",
            "origin",
            "+refs/heads/main:refs/remotes/origin/main",
        ],
    );
    let output = Command::new("git")
        .args([
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "Merge main from origin on beta",
            "origin/main",
        ])
        .current_dir(&beta.root)
        .env("LC_ALL", "C")
        .env("GIT_AUTHOR_NAME", "beta")
        .env("GIT_AUTHOR_EMAIL", "beta@test.invalid")
        .env("GIT_COMMITTER_NAME", "beta")
        .env("GIT_COMMITTER_EMAIL", "beta@test.invalid")
        .env_remove("GIT_DIR")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let marked = beta.read("Plan.md").unwrap();
    assert!(marked.contains("<<<<<<<"));
    beta.write("Plan.md", &format!("{marked}typed after the crash\n"));
    let report = beta.sync();
    assert!(report.recovered);
    let note = beta.read("Plan.md").unwrap();
    assert!(note.contains("five by beta") && !note.contains("<<<<<<<"));
    let copies: Vec<String> = beta
        .files()
        .into_iter()
        .filter(|f| f.contains(COPY_MARK))
        .collect();
    assert_eq!(copies.len(), 2, "{copies:?}");
    let texts: Vec<String> = copies.iter().map(|c| beta.read(c).unwrap()).collect();
    assert!(
        texts
            .iter()
            .any(|t| t.contains("five by alpha") && !t.contains("<<<<<<<"))
    );
    assert!(texts.iter().any(|t| t.contains("typed after the crash")));
    assert!(!beta.root.join(".git/MERGE_HEAD").exists());
}

#[test]
fn an_old_index_lock_is_cleared_and_a_fresh_one_waits() {
    let dir = scratch("lock");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    let lock = alpha.root.join(".git/index.lock");
    std::fs::write(&lock, "").unwrap();
    assert!(matches!(
        alpha.sync_with(&options("alpha")),
        Err(Error::Busy)
    ));
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    std::fs::File::options()
        .write(true)
        .open(&lock)
        .unwrap()
        .set_modified(old)
        .unwrap();
    alpha.write("Plan.md", &NOTE.replace("one\n", "one, after the lock\n"));
    alpha.sync();
    assert!(!lock.exists());
}

#[test]
fn a_stop_never_cuts_a_local_step_and_leaves_no_lock() {
    let dir = scratch("stop");
    let remote = server(&dir);
    let alpha = device(&dir, "alpha", &remote);
    alpha.write("Plan.md", NOTE);
    alpha.sync();
    alpha.write("Plan.md", &NOTE.replace("one\n", "one, before the stop\n"));
    let stop = AtomicBool::new(true);
    let result = sync(&alpha.root, &alpha.remote, &options("alpha"), &stop);
    assert!(matches!(result, Err(Error::Stopped)), "{result:?}");
    assert!(!alpha.root.join(".git/index.lock").exists());
    assert_eq!(pending_changes(&alpha.root), Some(0));
    alpha.sync();
    let beta = device(&dir, "beta", &remote);
    beta.sync();
    assert!(
        beta.read("Plan.md")
            .unwrap()
            .contains("one, before the stop")
    );
}
