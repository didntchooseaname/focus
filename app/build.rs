use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "src/tag_version.rs"]
mod tag_version;

const UNSTAMPED: &str = "0.1.0";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/tag_version.rs");
    let stamped = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let version = if stamped == UNSTAMPED {
        described().unwrap_or(stamped)
    } else {
        stamped
    };
    println!("cargo:rustc-env=FOCUS_VERSION={version}");
}

fn git(args: &[&str]) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|text| !text.is_empty())
}

fn described() -> Option<String> {
    watch_git();
    let description = git(&["describe", "--tags", "--long", "--match", "v[0-9]*"])?;
    tag_version::from_description(&description)
}

fn watch_git() {
    let Some(common) = git(&["rev-parse", "--path-format=absolute", "--git-common-dir"]) else {
        return;
    };
    let common = PathBuf::from(common);
    let mut watched = vec![common.join("packed-refs"), common.join("refs").join("tags")];
    if let Some(head) = git(&["rev-parse", "--path-format=absolute", "--git-path", "HEAD"]) {
        watched.push(PathBuf::from(head));
    }
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) {
        watched.push(common.join(branch));
    }
    for path in watched {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
