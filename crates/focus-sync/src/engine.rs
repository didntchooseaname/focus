use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use crate::git::{Git, LOCAL_WITHIN, Output, basic, classify, message_of, split_z};
use crate::{Error, Result, names};

const REMOTE: &str = "origin";
const PUSH_ATTEMPTS: usize = 3;
const PROBE_WITHIN: std::time::Duration = std::time::Duration::from_secs(60);
const LISTED_CONFLICTS: usize = 50;
const STALE_LOCK: std::time::Duration = std::time::Duration::from_secs(LOCAL_WITHIN.as_secs() + 60);
const ZERO_SHA: &str = "0000000000000000000000000000000000000000";
const EXCLUDE_BEGIN: &str = "# focus sync: begin";
const EXCLUDE_END: &str = "# focus sync: end";
pub const TRAILER: &str = "Focus-Device";

#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    pub user: String,
    pub secret: String,
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Token")
            .field("user", &self.user)
            .field("secret", &"<hidden>")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub url: String,
    pub token: Option<Token>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Direction {
    #[default]
    Both,
    SendOnly,
    ReceiveOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Resolution {
    #[default]
    KeepBoth,
    KeepLocal,
    KeepRemote,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub branch: String,
    pub direction: Direction,
    pub resolution: Resolution,
    pub device: String,
    pub message: String,
    pub identity: Option<Identity>,
    pub max_file_bytes: u64,
    pub leave_out: Vec<String>,
    pub deletion_limit: Option<usize>,
    pub confirmed: Confirmed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Confirmed {
    pub send: Vec<PathBuf>,
    pub apply: Vec<PathBuf>,
    pub keep: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Here,
    Server,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deletions {
    pub side: Side,
    pub paths: Vec<PathBuf>,
    pub device: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replaced {
    pub path: PathBuf,
    pub blob: String,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            branch: "main".into(),
            direction: Direction::Both,
            resolution: Resolution::KeepBoth,
            device: names::device_name(),
            message: "Sync from {device}".into(),
            identity: None,
            max_file_bytes: 50 * 1024 * 1024,
            leave_out: Vec::new(),
            deletion_limit: Some(10),
            confirmed: Confirmed::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Both,
    Local,
    Remote,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub path: PathBuf,
    pub copy: Option<PathBuf>,
    pub kept: Kept,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub started_repository: bool,
    pub sent: Vec<PathBuf>,
    pub received: Vec<PathBuf>,
    pub conflicts: Vec<Conflict>,
    pub too_large: Vec<(PathBuf, u64)>,
    pub replaced: Vec<Replaced>,
    pub kept: Vec<PathBuf>,
    pub recovered: bool,
    pub pushed: bool,
    pub head: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inspection {
    pub git: Option<String>,
    pub repository: Option<Repository>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Repository {
    pub top: PathBuf,
    pub inside: bool,
    pub branch: Option<String>,
    pub origin: Option<String>,
    pub unborn: bool,
    pub changes: usize,
    pub unfinished: Option<&'static str>,
}

pub fn inspect(root: &Path) -> Inspection {
    let stop = AtomicBool::new(false);
    let git = Git::new(root, &stop);
    let Ok(version) = git.text(&["--version"]) else {
        return Inspection::default();
    };
    let version = version
        .strip_prefix("git version ")
        .unwrap_or(&version)
        .to_string();
    let repository = (|| -> Option<Repository> {
        let top = PathBuf::from(git.try_text(&["rev-parse", "--show-toplevel"]).ok()??);
        let inside = !same_folder(&top, root);
        let branch = git
            .try_text(&["symbolic-ref", "-q", "--short", "HEAD"])
            .ok()
            .flatten();
        let origin = git.try_text(&["remote", "get-url", REMOTE]).ok().flatten();
        let unborn = git
            .try_text(&["rev-parse", "-q", "--verify", "HEAD^{commit}"])
            .ok()
            .flatten()
            .is_none();
        let changes = git
            .local(&["status", "--porcelain", "-z", "--untracked-files=all"])
            .map(|bytes| bytes.split(|b| *b == 0).filter(|p| p.len() > 3).count())
            .unwrap_or(0);
        let unfinished = git_dir(&git).ok().and_then(|dir| unfinished(&dir));
        Some(Repository {
            top,
            inside,
            branch,
            origin,
            unborn,
            changes,
            unfinished,
        })
    })();
    Inspection {
        git: Some(version),
        repository,
    }
}

pub fn probe(remote: &Remote) -> Result<Vec<String>> {
    let stop = AtomicBool::new(false);
    let mut git = Git::new(&std::env::temp_dir(), &stop);
    git.configure(&settings(remote));
    let args: [&OsStr; 3] = [
        "ls-remote".as_ref(),
        "--heads".as_ref(),
        remote.url.as_ref(),
    ];
    let output = git.run(&args, PROBE_WITHIN)?;
    if !output.success {
        return Err(classify("ls-remote", &output));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter_map(|(_, name)| name.strip_prefix("refs/heads/"))
        .map(str::to_string)
        .collect())
}

pub fn pending_changes(root: &Path) -> Option<usize> {
    let stop = AtomicBool::new(false);
    let git = Git::new(root, &stop);
    let bytes = git
        .local(&["status", "--porcelain", "-z", "--untracked-files=all"])
        .ok()?;
    Some(bytes.split(|b| *b == 0).filter(|p| p.len() > 3).count())
}

pub fn restore(root: &Path, paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let stop = AtomicBool::new(false);
    let git = Git::new(root, &stop);
    if head(&git)?.is_none() {
        return Ok(Vec::new());
    }
    let known = tree_paths(&git, "HEAD")?;
    let paths: Vec<PathBuf> = paths
        .iter()
        .filter(|p| known.contains(*p))
        .cloned()
        .collect();
    if !paths.is_empty() {
        git.with_paths(&["checkout", "HEAD"], &paths)?;
    }
    Ok(paths)
}

pub fn blob(root: &Path, sha: &str) -> Result<Vec<u8>> {
    let stop = AtomicBool::new(false);
    Git::new(root, &stop).local(&["cat-file", "blob", sha])
}

pub fn sync(root: &Path, remote: &Remote, options: &Options, stop: &AtomicBool) -> Result<Report> {
    let mut git = Git::new(root, stop);
    git.configure(&settings(remote));
    let mut report = Report {
        started_repository: prepare(&git, root, remote, options)?,
        ..Report::default()
    };
    let interrupted = check_state(&git, options)?;
    set_identity(&mut git, options)?;
    if let Some(merge) = interrupted {
        finish_merge(&git, options, &merge, &mut report)?;
        report.recovered = true;
    }
    commit_local(&git, options, &mut report)?;
    for attempt in 1..=PUSH_ATTEMPTS {
        let theirs = fetch(&git, &options.branch)?;
        git.stopped()?;
        let ours = head(&git)?;
        match options.direction {
            Direction::SendOnly => {
                if let (Some(theirs), Some(ours)) = (&theirs, &ours)
                    && count(&git, ours, theirs)?.1 > 0
                {
                    return Err(Error::RemoteAhead);
                }
            }
            _ => {
                if let (Some(ours), Some(theirs)) = (&ours, &theirs) {
                    guard_incoming(&git, options, ours, theirs)?;
                }
                integrate(
                    &git,
                    options,
                    ours.as_deref(),
                    theirs.as_deref(),
                    &mut report,
                )?;
                if let Some(ours) = &ours {
                    keep_deleted(&git, options, ours, &mut report)?;
                }
            }
        }
        if options.direction == Direction::ReceiveOnly {
            break;
        }
        match push(&git, &options.branch, theirs.as_deref())? {
            Pushed::Done => {
                report.pushed = true;
                break;
            }
            Pushed::Nothing => break,
            Pushed::Rejected if attempt < PUSH_ATTEMPTS => continue,
            Pushed::Rejected => {
                return Err(Error::PushRefused(
                    "the repository kept changing during the sync".into(),
                ));
            }
        }
    }
    report.head = head(&git)?;
    report.sent.sort();
    report.sent.dedup();
    report.received.sort();
    report.received.dedup();
    report.kept.sort();
    report.kept.dedup();
    Ok(report)
}

fn tree_paths(git: &Git, commit: &str) -> Result<BTreeSet<PathBuf>> {
    Ok(
        split_z(&git.local(&["ls-tree", "-r", "-z", "--name-only", commit])?)
            .into_iter()
            .collect(),
    )
}

fn deletions_of(bytes: &[u8]) -> Vec<PathBuf> {
    let mut fields = bytes.split(|b| *b == 0).filter(|f| !f.is_empty());
    let mut out = Vec::new();
    while let Some(status) = fields.next() {
        let status = String::from_utf8_lossy(status);
        let paths = if status.starts_with(['R', 'C']) { 2 } else { 1 };
        let mut last = None;
        for _ in 0..paths {
            last = fields.next();
        }
        if status == "D"
            && let Some(path) = last
        {
            out.push(crate::git::path_of(path));
        }
    }
    out
}

fn guard_incoming(git: &Git, options: &Options, ours: &str, theirs: &str) -> Result<()> {
    let Some(limit) = options.deletion_limit else {
        return Ok(());
    };
    let Some(base) = git.try_text(&["merge-base", ours, theirs])? else {
        return Ok(());
    };
    if base == theirs {
        return Ok(());
    }
    let present = tree_paths(git, ours)?;
    // A file changed here since the common state stays whatever the server did: it is not
    // among the deletions to confirm.
    let changed: HashSet<PathBuf> =
        split_z(&git.local(&["diff", "--name-only", "-z", "--no-renames", &base, ours])?)
            .into_iter()
            .collect();
    let deleted: Vec<PathBuf> =
        deletions_of(&git.local(&["diff", "--name-status", "-z", "-M", &base, theirs])?)
            .into_iter()
            .filter(|path| present.contains(path) && !changed.contains(path))
            .collect();
    let waiting = deleted
        .iter()
        .filter(|p| !options.confirmed.apply.contains(p) && !options.confirmed.keep.contains(p))
        .count();
    if waiting <= limit {
        return Ok(());
    }
    let device = device_in(git, &[&format!("{base}..{theirs}"), "--diff-filter=D"]);
    Err(Error::Deletions(Deletions {
        side: Side::Server,
        paths: deleted,
        device,
    }))
}

fn keep_deleted(git: &Git, options: &Options, ours: &str, report: &mut Report) -> Result<()> {
    if options.confirmed.keep.is_empty() {
        return Ok(());
    }
    let before = tree_paths(git, ours)?;
    let now = tree_paths(git, "HEAD")?;
    let back: Vec<PathBuf> = options
        .confirmed
        .keep
        .iter()
        .filter(|p| before.contains(*p) && !now.contains(*p))
        .filter(|p| git.dir().join(p).symlink_metadata().is_err())
        .cloned()
        .collect();
    if back.is_empty() {
        return Ok(());
    }
    git.with_paths(&["checkout", ours], &back)?;
    let subject = format!(
        "Keep {} files deleted on another device, on {}",
        back.len(),
        options.device
    );
    let trailer = format!("{TRAILER}: {}", options.device);
    git.local(&["commit", "-q", "-m", &subject, "-m", &trailer])?;
    report.received.retain(|p| !back.contains(p));
    report.kept.extend(back);
    Ok(())
}

struct Interrupted {
    theirs: String,
    message: String,
}

fn interrupted_merge(dir: &Path, options: &Options) -> Option<Interrupted> {
    let theirs = std::fs::read_to_string(dir.join("MERGE_HEAD")).ok()?;
    let theirs = theirs.lines().next()?.trim().to_string();
    let message = std::fs::read_to_string(dir.join("MERGE_MSG")).ok()?;
    let message = message.lines().next()?.trim().to_string();
    let ours = format!("Merge {} from {REMOTE} on ", options.branch);
    (message.starts_with(&ours) && !theirs.is_empty()).then_some(Interrupted { theirs, message })
}

fn finish_merge(
    git: &Git,
    options: &Options,
    merge: &Interrupted,
    report: &mut Report,
) -> Result<()> {
    let unmerged = git.local(&["ls-files", "-u", "-z"])?;
    if unmerged.is_empty() {
        let trailer = format!("{TRAILER}: {}", options.device);
        git.local(&[
            "commit",
            "-q",
            "--no-edit",
            "-m",
            &merge.message,
            "-m",
            &trailer,
        ])?;
        return Ok(());
    }
    let stamp = jiff::ZonedDateTime::now()
        .strftime("%Y%m%d%H%M%S")
        .to_string();
    for (path, stages) in unmerged_entries(&unmerged) {
        let absolute = git.dir().join(&path);
        let Ok(bytes) = std::fs::read(&absolute) else {
            continue;
        };
        let hash = git.text(&["hash-object", "--", &path.to_string_lossy()])?;
        let known = [&stages.ours, &stages.theirs]
            .into_iter()
            .flatten()
            .any(|(_, sha)| *sha == hash);
        if known {
            continue;
        }
        let copy = free_copy_path(git.dir(), &path, Some(&options.device), &stamp);
        let target = git.dir().join(&copy);
        std::fs::write(&target, bytes).map_err(|source| Error::Io {
            path: target.clone(),
            source,
        })?;
        git.with_paths(&["add", "-f"], std::slice::from_ref(&copy))?;
    }
    resolve(
        git,
        options,
        &merge.theirs,
        &unmerged,
        &merge.message,
        report,
    )
}

pub(crate) fn settings(remote: &Remote) -> Vec<(String, String)> {
    let mut out = vec![
        ("core.askPass".to_string(), String::new()),
        ("http.lowSpeedLimit".to_string(), "1000".to_string()),
        ("http.lowSpeedTime".to_string(), "60".to_string()),
    ];
    if let (Some(token), Some(prefix)) = (&remote.token, url_prefix(&remote.url)) {
        out.push((
            format!("http.{prefix}.extraHeader"),
            format!("Authorization: Basic {}", basic(&token.user, &token.secret)),
        ));
        out.push((format!("credential.{prefix}.helper"), String::new()));
    }
    out
}

fn url_prefix(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .map(|r| ("https://", r))
        .or_else(|| url.strip_prefix("http://").map(|r| ("http://", r)))?;
    let host = rest.1.split('/').next()?;
    let host = host.rsplit('@').next()?;
    (!host.is_empty()).then(|| format!("{}{host}/", rest.0))
}

fn same_folder(a: &Path, b: &Path) -> bool {
    let canonical = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    canonical(a) == canonical(b)
}

fn git_dir(git: &Git) -> Result<PathBuf> {
    Ok(PathBuf::from(
        git.text(&["rev-parse", "--absolute-git-dir"])?,
    ))
}

fn unfinished(dir: &Path) -> Option<&'static str> {
    [
        ("MERGE_HEAD", "merge"),
        ("rebase-merge", "rebase"),
        ("rebase-apply", "rebase"),
        ("CHERRY_PICK_HEAD", "cherry-pick"),
        ("REVERT_HEAD", "revert"),
    ]
    .into_iter()
    .find(|(name, _)| dir.join(name).exists())
    .map(|(_, kind)| kind)
}

fn prepare(git: &Git, root: &Path, remote: &Remote, options: &Options) -> Result<bool> {
    git.text(&["--version"])?;
    let top = git.try_text(&["rev-parse", "--show-toplevel"])?;
    let started = match top {
        Some(top) if same_folder(Path::new(&top), root) => false,
        Some(top) => return Err(Error::InsideRepository(PathBuf::from(top))),
        None => {
            git.local(&["init", "-q"])?;
            git.local(&[
                "symbolic-ref",
                "HEAD",
                &format!("refs/heads/{}", options.branch),
            ])?;
            true
        }
    };
    match git.try_text(&["remote", "get-url", REMOTE])? {
        Some(url) if url == remote.url => {}
        Some(_) => {
            git.local(&["remote", "set-url", REMOTE, &remote.url])?;
        }
        None => {
            git.local(&["remote", "add", REMOTE, &remote.url])?;
        }
    }
    write_excludes(git, &options.leave_out)?;
    Ok(started)
}

fn write_excludes(git: &Git, patterns: &[String]) -> Result<()> {
    let path = PathBuf::from(git.text(&["rev-parse", "--git-path", "info/exclude"])?);
    let path = if path.is_absolute() {
        path
    } else {
        git.dir().join(path)
    };
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    let mut kept: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in current.lines() {
        match line.trim() {
            EXCLUDE_BEGIN => inside = true,
            EXCLUDE_END => inside = false,
            _ if inside => {}
            _ => kept.push(line),
        }
    }
    let mut text = kept.join("\n");
    let patterns: Vec<&str> = patterns
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect();
    if !patterns.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(EXCLUDE_BEGIN);
        text.push('\n');
        for pattern in patterns {
            text.push_str(pattern);
            text.push('\n');
        }
        text.push_str(EXCLUDE_END);
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    if text == current {
        return Ok(());
    }
    let io = |source| Error::Io {
        path: path.clone(),
        source,
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(io)?;
    }
    std::fs::write(&path, text).map_err(io)
}

fn check_state(git: &Git, options: &Options) -> Result<Option<Interrupted>> {
    let dir = git_dir(git)?;
    let lock = dir.join("index.lock");
    if lock.exists() {
        let stale = lock
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|at| at.elapsed().ok())
            .is_some_and(|age| age > STALE_LOCK);
        if !stale {
            return Err(Error::Busy);
        }
        std::fs::remove_file(&lock).map_err(|source| Error::Io {
            path: lock.clone(),
            source,
        })?;
    }
    let mut interrupted = None;
    if let Some(kind) = unfinished(&dir) {
        interrupted = (kind == "merge")
            .then(|| interrupted_merge(&dir, options))
            .flatten();
        if interrupted.is_none() {
            return Err(Error::Unfinished(kind));
        }
    }
    let Some(branch) = git.try_text(&["symbolic-ref", "-q", "--short", "HEAD"])? else {
        return Err(Error::Detached);
    };
    if branch != options.branch {
        if head(git)?.is_some() {
            return Err(Error::OtherBranch {
                current: branch,
                wanted: options.branch.clone(),
            });
        }
        git.local(&[
            "symbolic-ref",
            "HEAD",
            &format!("refs/heads/{}", options.branch),
        ])?;
    }
    Ok(interrupted)
}

fn set_identity(git: &mut Git, options: &Options) -> Result<()> {
    let identity = match &options.identity {
        Some(identity) => identity.clone(),
        None => {
            let name = git.try_text(&["config", "user.name"])?.unwrap_or_default();
            let email = git.try_text(&["config", "user.email"])?.unwrap_or_default();
            if !name.is_empty() && !email.is_empty() {
                return Ok(());
            }
            Identity {
                name: if name.is_empty() {
                    options.device.clone()
                } else {
                    name
                },
                email: if email.is_empty() {
                    format!(
                        "focus@{}.invalid",
                        options
                            .device
                            .to_lowercase()
                            .replace(|c: char| !c.is_ascii_alphanumeric(), "-")
                    )
                } else {
                    email
                },
            }
        }
    };
    for (role, value) in [("NAME", &identity.name), ("EMAIL", &identity.email)] {
        git.set_env(&format!("GIT_AUTHOR_{role}"), value.as_str());
        git.set_env(&format!("GIT_COMMITTER_{role}"), value.as_str());
    }
    Ok(())
}

pub(crate) fn head(git: &Git) -> Result<Option<String>> {
    git.try_text(&["rev-parse", "-q", "--verify", "HEAD^{commit}"])
}

fn render(template: &str, options: &Options, count: usize) -> String {
    let date = jiff::ZonedDateTime::now()
        .strftime("%Y-%m-%d %H:%M")
        .to_string();
    let text = template
        .replace("{device}", &options.device)
        .replace("{date}", &date)
        .replace("{count}", &count.to_string());
    let text = text.trim();
    if text.is_empty() {
        format!("Sync from {}", options.device)
    } else {
        text.to_string()
    }
}

fn commit_local(git: &Git, options: &Options, report: &mut Report) -> Result<()> {
    git.local(&["add", "--all"])?;
    let staged = split_z(&git.local(&[
        "diff",
        "--cached",
        "--name-only",
        "-z",
        "--no-renames",
        "--diff-filter=AM",
    ])?);
    let large: Vec<(PathBuf, u64)> = staged
        .into_iter()
        .filter_map(|path| {
            let size = std::fs::symlink_metadata(git.dir().join(&path)).ok()?.len();
            (size > options.max_file_bytes).then_some((path, size))
        })
        .collect();
    if !large.is_empty() {
        let paths: Vec<PathBuf> = large.iter().map(|(p, _)| p.clone()).collect();
        if head(git)?.is_some() {
            git.with_paths(&["reset", "-q"], &paths)?;
        } else {
            git.with_paths(&["rm", "--cached", "-q"], &paths)?;
        }
        report.too_large = large;
    }
    if let Some(limit) = options.deletion_limit
        && head(git)?.is_some()
    {
        let deleted =
            deletions_of(&git.local(&["diff", "--cached", "--name-status", "-z", "-M"])?);
        let waiting = deleted
            .iter()
            .filter(|p| !options.confirmed.send.contains(p))
            .count();
        if waiting > limit {
            return Err(Error::Deletions(Deletions {
                side: Side::Here,
                paths: deleted,
                device: None,
            }));
        }
    }
    let changed =
        split_z(&git.local(&["diff", "--cached", "--name-only", "-z", "--no-renames"])?);
    if changed.is_empty() {
        return Ok(());
    }
    let subject = render(&options.message, options, changed.len());
    let trailer = format!("{TRAILER}: {}", options.device);
    git.local(&["commit", "-q", "-m", &subject, "-m", &trailer])?;
    report.sent = changed;
    Ok(())
}

fn fetch(git: &Git, branch: &str) -> Result<Option<String>> {
    let tracking = format!("refs/remotes/{REMOTE}/{branch}");
    let refspec = format!("+refs/heads/{branch}:{tracking}");
    let args: [&OsStr; 4] = [
        "fetch".as_ref(),
        "--no-tags".as_ref(),
        REMOTE.as_ref(),
        refspec.as_ref(),
    ];
    let output = git.network(&args)?;
    if !output.success {
        if output.stderr.contains("couldn't find remote ref") {
            let _ = git.try_text(&["update-ref", "-d", &tracking]);
            return Ok(None);
        }
        return Err(classify("fetch", &output));
    }
    git.try_text(&[
        "rev-parse",
        "-q",
        "--verify",
        &format!("{tracking}^{{commit}}"),
    ])
}

fn count(git: &Git, ours: &str, theirs: &str) -> Result<(usize, usize)> {
    let text = git.text(&[
        "rev-list",
        "--left-right",
        "--count",
        &format!("{ours}...{theirs}"),
    ])?;
    let mut parts = text
        .split_whitespace()
        .map(|n| n.parse::<usize>().unwrap_or(0));
    Ok((parts.next().unwrap_or(0), parts.next().unwrap_or(0)))
}

fn integrate(
    git: &Git,
    options: &Options,
    ours: Option<&str>,
    theirs: Option<&str>,
    report: &mut Report,
) -> Result<()> {
    let Some(theirs) = theirs else {
        return Ok(());
    };
    let Some(ours) = ours else {
        merge(git, &["merge", "-q", "--ff-only", theirs])?;
        report.received.extend(split_z(&git.local(&[
            "ls-tree",
            "-r",
            "-z",
            "--name-only",
            "HEAD",
        ])?));
        return Ok(());
    };
    let (ahead, behind) = count(git, ours, theirs)?;
    if behind == 0 {
        return Ok(());
    }
    if ahead == 0 {
        merge(git, &["merge", "-q", "--ff-only", theirs])?;
    } else {
        let message = format!(
            "Merge {} from {REMOTE} on {}",
            options.branch, options.device
        );
        let args = [
            "merge",
            "-q",
            "--no-ff",
            "--no-edit",
            "--allow-unrelated-histories",
            "-m",
            &message,
            theirs,
        ];
        let args_os: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        let output = git.run(&args_os, crate::git::LOCAL_WITHIN)?;
        if !output.success {
            let unmerged = git.local(&["ls-files", "-u", "-z"])?;
            if unmerged.is_empty() {
                abandon_merge(git);
                return Err(merge_error(&output));
            }
            if let Err(error) = resolve(git, options, theirs, &unmerged, &message, report) {
                abandon_merge(git);
                return Err(error);
            }
        }
    }
    record_changes(git, ours, report)
}

fn record_changes(git: &Git, ours: &str, report: &mut Report) -> Result<()> {
    let raw = git.local(&[
        "diff",
        "--raw",
        "-z",
        "--no-renames",
        "--no-abbrev",
        ours,
        "HEAD",
    ])?;
    let mut fields = raw.split(|b| *b == 0).filter(|f| !f.is_empty());
    while let (Some(head), Some(path)) = (fields.next(), fields.next()) {
        let head = String::from_utf8_lossy(head);
        let path = crate::git::path_of(path);
        let before = head.split_whitespace().nth(2).unwrap_or(ZERO_SHA);
        if before != ZERO_SHA && !head.starts_with(":160000") {
            report.replaced.push(Replaced {
                path: path.clone(),
                blob: before.to_string(),
            });
        }
        report.received.push(path);
    }
    Ok(())
}

fn merge(git: &Git, args: &[&str]) -> Result<()> {
    let args_os: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
    let output = git.run(&args_os, crate::git::LOCAL_WITHIN)?;
    if output.success {
        Ok(())
    } else {
        abandon_merge(git);
        Err(merge_error(&output))
    }
}

fn merge_error(output: &Output) -> Error {
    let text = format!(
        "{}{}",
        output.stderr,
        String::from_utf8_lossy(&output.stdout)
    );
    if text.contains("would be overwritten") || text.contains("untracked working tree files") {
        Error::Changed
    } else {
        classify("merge", output)
    }
}

fn abandon_merge(git: &Git) {
    if let Ok(dir) = git_dir(git)
        && dir.join("MERGE_HEAD").exists()
    {
        let _ = git.try_text(&["merge", "--abort"]);
    }
}

#[derive(Default, Clone)]
struct Stages {
    base: Option<(String, String)>,
    ours: Option<(String, String)>,
    theirs: Option<(String, String)>,
}

fn unmerged_entries(bytes: &[u8]) -> BTreeMap<PathBuf, Stages> {
    let mut out: BTreeMap<PathBuf, Stages> = BTreeMap::new();
    for record in bytes.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let Some(tab) = record.iter().position(|b| *b == b'\t') else {
            continue;
        };
        let head = String::from_utf8_lossy(&record[..tab]);
        let path = crate::git::path_of(&record[tab + 1..]);
        let mut fields = head.split_whitespace();
        let (Some(mode), Some(sha), Some(stage)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let entry = Some((mode.to_string(), sha.to_string()));
        let stages = out.entry(path).or_default();
        match stage {
            "1" => stages.base = entry,
            "2" => stages.ours = entry,
            "3" => stages.theirs = entry,
            _ => {}
        }
    }
    out
}

const GITLINK: &str = "160000";
const SYMLINK: &str = "120000";

fn resolve(
    git: &Git,
    options: &Options,
    theirs: &str,
    unmerged: &[u8],
    message: &str,
    report: &mut Report,
) -> Result<()> {
    let entries = unmerged_entries(unmerged);
    let stamp = jiff::ZonedDateTime::now()
        .strftime("%Y%m%d%H%M%S")
        .to_string();
    let mut add: Vec<PathBuf> = Vec::new();
    let mut remove: Vec<PathBuf> = Vec::new();
    let mut conflicts: Vec<Conflict> = Vec::new();
    for (path, stages) in entries {
        let modes = [&stages.base, &stages.ours, &stages.theirs];
        if modes.into_iter().flatten().any(|(mode, _)| mode == GITLINK) {
            return Err(Error::Git {
                step: "merge".into(),
                message: format!("{} is a submodule changed on both sides", path.display()),
            });
        }
        let take = |side: &str| -> Result<()> {
            git.with_paths(&["checkout", side], std::slice::from_ref(&path))
        };
        let Some(decision) = decide(
            stages.ours.is_some(),
            stages.theirs.is_some(),
            options.resolution,
        ) else {
            remove.push(path);
            continue;
        };
        let (copy, kept) = match decision {
            Decision::Both => match &stages.theirs {
                Some((mode, sha)) if mode != SYMLINK => {
                    take("--ours")?;
                    let device = device_of(git, theirs, &path);
                    let copy = free_copy_path(git.dir(), &path, device.as_deref(), &stamp);
                    write_blob(git, sha, &git.dir().join(&copy))?;
                    add.extend([path.clone(), copy.clone()]);
                    (Some(copy), Kept::Both)
                }
                _ => {
                    take("--ours")?;
                    add.push(path.clone());
                    (None, Kept::Local)
                }
            },
            Decision::Ours => {
                take("--ours")?;
                add.push(path.clone());
                if let Some((mode, sha)) = &stages.theirs
                    && mode != SYMLINK
                {
                    report.replaced.push(Replaced {
                        path: path.clone(),
                        blob: sha.clone(),
                    });
                }
                (None, Kept::Local)
            }
            Decision::Theirs => {
                take("--theirs")?;
                add.push(path.clone());
                (None, Kept::Remote)
            }
        };
        conflicts.push(Conflict { path, copy, kept });
    }
    if !remove.is_empty() {
        git.with_paths(&["rm", "-q", "--cached", "--ignore-unmatch"], &remove)?;
        for path in &remove {
            let absolute = git.dir().join(path);
            if absolute.symlink_metadata().is_ok() {
                std::fs::remove_file(&absolute).map_err(|source| Error::Io {
                    path: absolute.clone(),
                    source,
                })?;
            }
        }
    }
    if !add.is_empty() {
        git.with_paths(&["add", "-f"], &add)?;
    }
    if !git.local(&["ls-files", "-u", "-z"])?.is_empty() {
        return Err(Error::Git {
            step: "merge".into(),
            message: "some files are still unmerged".into(),
        });
    }
    let mut details = String::new();
    if !conflicts.is_empty() {
        details.push_str("Changed on both sides:\n");
        for conflict in conflicts.iter().take(LISTED_CONFLICTS) {
            details.push_str(&format!("- {}", conflict.path.display()));
            if let Some(copy) = &conflict.copy {
                details.push_str(&format!(" (other version in {})", copy.display()));
            }
            details.push('\n');
        }
        if conflicts.len() > LISTED_CONFLICTS {
            details.push_str(&format!(
                "- and {} more\n",
                conflicts.len() - LISTED_CONFLICTS
            ));
        }
    }
    let trailer = format!("{TRAILER}: {}", options.device);
    let mut args = vec!["commit", "-q", "--no-edit", "-m", message];
    if !details.is_empty() {
        args.extend(["-m", details.trim_end()]);
    }
    args.extend(["-m", &trailer]);
    git.local(&args)?;
    report.conflicts.extend(conflicts);
    Ok(())
}

enum Decision {
    Both,
    Ours,
    Theirs,
}

fn decide(ours: bool, theirs: bool, resolution: Resolution) -> Option<Decision> {
    Some(match (ours, theirs, resolution) {
        (true, true, Resolution::KeepBoth) => Decision::Both,
        (true, true, Resolution::KeepLocal) => Decision::Ours,
        (true, true, Resolution::KeepRemote) => Decision::Theirs,
        (true, false, _) => Decision::Ours,
        (false, true, _) => Decision::Theirs,
        (false, false, _) => return None,
    })
}

fn device_of(git: &Git, theirs: &str, path: &Path) -> Option<String> {
    let format = format!("--format=%(trailers:key={TRAILER},valueonly,separator=%x20)%x00%an");
    let args: Vec<&OsStr> = vec![
        "log".as_ref(),
        "-1".as_ref(),
        format.as_ref(),
        theirs.as_ref(),
        "--".as_ref(),
        path.as_os_str(),
    ];
    let output = git.run(&args, crate::git::LOCAL_WITHIN).ok()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let (trailer, author) = text.split_once('\0')?;
    [trailer.trim(), author.trim()]
        .into_iter()
        .find(|s| !s.is_empty())
        .and_then(names::clean_device)
}

fn device_in(git: &Git, range: &[&str]) -> Option<String> {
    let format = format!("--format=%(trailers:key={TRAILER},valueonly,separator=%x20)%x00%an");
    let mut args: Vec<&str> = vec!["log", "-1", &format];
    args.extend(range);
    let text = String::from_utf8_lossy(&git.local(&args).ok()?).into_owned();
    let (trailer, author) = text.split_once('\0')?;
    [trailer.trim(), author.trim()]
        .into_iter()
        .find(|s| !s.is_empty())
        .and_then(names::clean_device)
}

fn free_copy_path(root: &Path, path: &Path, device: Option<&str>, stamp: &str) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let folder = path.parent().unwrap_or(Path::new(""));
    let mut stamp_number: u64 = stamp.parse().unwrap_or(0);
    loop {
        let candidate = folder.join(names::copy_name(
            &name,
            device,
            &format!("{stamp_number:014}"),
        ));
        if root.join(&candidate).symlink_metadata().is_err() {
            return candidate;
        }
        stamp_number += 1;
    }
}

fn write_blob(git: &Git, sha: &str, to: &Path) -> Result<()> {
    let bytes = git.local(&["cat-file", "blob", sha])?;
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|source| Error::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    std::fs::write(to, bytes).map_err(|source| Error::Io {
        path: to.to_path_buf(),
        source,
    })
}

enum Pushed {
    Done,
    Nothing,
    Rejected,
}

fn push(git: &Git, branch: &str, theirs: Option<&str>) -> Result<Pushed> {
    let Some(ours) = head(git)? else {
        return Ok(Pushed::Nothing);
    };
    if theirs == Some(ours.as_str()) {
        return Ok(Pushed::Nothing);
    }
    let target = format!("HEAD:refs/heads/{branch}");
    let args: [&OsStr; 5] = [
        "push".as_ref(),
        "--porcelain".as_ref(),
        "--set-upstream".as_ref(),
        REMOTE.as_ref(),
        target.as_ref(),
    ];
    let output = git.network(&args)?;
    if output.success {
        return Ok(Pushed::Done);
    }
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        output.stderr
    );
    if text.contains("[rejected]")
        && (text.contains("fetch first") || text.contains("non-fast-forward"))
    {
        return Ok(Pushed::Rejected);
    }
    if let Some(reason) = text
        .lines()
        .find(|l| l.contains("[remote rejected]") || l.contains("pre-receive hook declined"))
    {
        return Err(Error::PushRefused(
            text.lines()
                .filter(|l| l.trim_start().starts_with("remote:"))
                .map(|l| l.trim_start().trim_start_matches("remote:").trim())
                .filter(|l| !l.is_empty())
                .take(3)
                .chain(std::iter::once(reason.trim()))
                .collect::<Vec<_>>()
                .join(" "),
        ));
    }
    let error = classify("push", &output);
    if let Error::Git { .. } = error {
        return Err(Error::PushRefused(message_of(&output)));
    }
    Err(error)
}
