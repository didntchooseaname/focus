use std::path::{Path, PathBuf};

const MOST_ENTRIES: usize = 200_000;
const SKIPPED: [&str; 3] = [".git", "node_modules", ".trash"];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Survey {
    pub links_outside: Vec<PathBuf>,
    pub plugins: Vec<String>,
    pub cut: bool,
}

impl Survey {
    pub fn notable(&self) -> bool {
        !self.links_outside.is_empty() || !self.plugins.is_empty()
    }
}

pub fn survey(root: &Path) -> Survey {
    let Ok(real_root) = dunce::canonicalize(root) else {
        return Survey::default();
    };
    let mut survey = Survey {
        plugins: plugins(&real_root),
        ..Survey::default()
    };
    let mut pending = vec![real_root.clone()];
    let mut seen = 0usize;
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            seen += 1;
            if seen > MOST_ENTRIES {
                survey.cut = true;
                return finish(survey);
            }
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                if leaves(&real_root, &path) {
                    let shown = path.strip_prefix(&real_root).unwrap_or(&path);
                    survey.links_outside.push(shown.to_path_buf());
                }
            } else if kind.is_dir()
                && !SKIPPED.contains(&entry.file_name().to_string_lossy().as_ref())
            {
                pending.push(path);
            }
        }
    }
    finish(survey)
}

fn finish(mut survey: Survey) -> Survey {
    survey.links_outside.sort();
    survey.plugins.sort();
    survey
}

fn plugins(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join(".obsidian").join("plugins")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|k| k.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

fn leaves(root: &Path, link: &Path) -> bool {
    if let Ok(real) = dunce::canonicalize(link) {
        return !real.starts_with(root);
    }
    let Ok(target) = std::fs::read_link(link) else {
        return true;
    };
    if target.is_absolute() {
        return !target.starts_with(root);
    }
    let Some(parent) = link.parent().and_then(|p| p.strip_prefix(root).ok()) else {
        return true;
    };
    super::fsx::normalize(&parent.join(target)).is_none()
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn fresh(name: &str) -> PathBuf {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-tmp/trust")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("vault/Daily")).unwrap();
        std::fs::create_dir_all(dir.join("outside")).unwrap();
        std::fs::write(dir.join("vault/Note.md"), "# Note\n").unwrap();
        dir
    }

    #[test]
    fn a_trusted_vault_is_known_by_its_real_path() {
        let dir = fresh("trusted");
        let vault = dir.join("vault");
        symlink(&vault, dir.join("alias")).unwrap();
        let mut settings = crate::settings::Settings::default();
        assert!(!settings.trusts(&vault));
        settings.trust(&dir.join("alias"));
        assert!(settings.trusts(&vault));
        settings.trust(&vault);
        assert_eq!(settings.trusted_vaults.len(), 1);
        assert!(!settings.trusts(&dir.join("outside")));
    }

    #[test]
    fn a_plain_vault_has_nothing_to_report() {
        let dir = fresh("plain");
        symlink("Note.md", dir.join("vault/Alias.md")).unwrap();
        symlink("../Note.md", dir.join("vault/Daily/Up.md")).unwrap();
        let survey = survey(&dir.join("vault"));
        assert_eq!(survey, Survey::default());
        assert!(!survey.notable());
    }

    #[test]
    fn links_that_leave_the_vault_and_plugins_are_reported() {
        let dir = fresh("received");
        let vault = dir.join("vault");
        symlink(dir.join("outside"), vault.join("Daily/autostart")).unwrap();
        symlink("../../outside/x.md", vault.join("Daily/Escape.md")).unwrap();
        symlink("/nowhere/at/all.md", vault.join("Dangling.md")).unwrap();
        symlink("Missing.md", vault.join("Later.md")).unwrap();
        std::fs::create_dir_all(vault.join(".obsidian/plugins/dataview")).unwrap();
        std::fs::create_dir_all(vault.join(".obsidian/plugins/shell-commands")).unwrap();
        std::fs::create_dir_all(vault.join(".git")).unwrap();
        symlink("/etc", vault.join(".git/ignored")).unwrap();
        let survey = survey(&vault);
        assert_eq!(
            survey.links_outside,
            [
                PathBuf::from("Dangling.md"),
                PathBuf::from("Daily/Escape.md"),
                PathBuf::from("Daily/autostart"),
            ]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
        );
        assert_eq!(survey.plugins, ["dataview", "shell-commands"]);
        assert!(survey.notable());
        assert!(!survey.cut);
    }
}
