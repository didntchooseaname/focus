use std::path::{Path, PathBuf};

use gpui::{AppContext as _, Context, Window};

use crate::editor::ViewMode;
use crate::shell::Shell;

fn attachment_folder(note: &Path, folder: &str) -> PathBuf {
    match folder.strip_prefix("./") {
        Some(rest) => note.parent().unwrap_or(Path::new("")).join(rest),
        None => PathBuf::from(folder.trim_start_matches('/')),
    }
}

pub(crate) struct Paste {
    pub note: focus_core::NoteId,
    pub note_path: PathBuf,
    pub bytes: Vec<u8>,
    pub extension: String,
    pub original_name: Option<String>,
    pub heading: Option<String>,
    pub directory: Option<PathBuf>,
    pub default_directory: Option<PathBuf>,
    pub name_prefix: Option<String>,
    pub policy: focus_core::AttachmentPolicy,
    pub engagements: Option<PathBuf>,
}

pub(crate) struct Pasted {
    pub result: focus_core::Result<focus_core::SavedAttachment>,
    pub evidence: bool,
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

pub(crate) fn save_paste(vault: &focus_core::Vault, paste: Paste, now: i64) -> Pasted {
    let root = vault.root();
    let evidence = match (&paste.directory, &paste.engagements) {
        (None, Some(engagements)) => {
            focus_ops::evidence::finding_folder(root, engagements, &paste.note_path)
        }
        _ => None,
    };
    let mut policy = paste.policy;
    let (directory, original_name, heading, name_prefix) = match &evidence {
        Some(folder) => {
            policy.readable_names = false;
            let name = focus_ops::evidence::file_name(
                now,
                paste.original_name.as_deref(),
                &paste.extension,
                &focus_ops::evidence::names_in(&root.join(folder)),
            );
            (Some(folder.clone()), Some(name), None, None)
        }
        None => (
            paste.directory.or(paste.default_directory),
            paste.original_name,
            paste.heading,
            paste.name_prefix,
        ),
    };
    let request = focus_core::AttachmentRequest {
        note: paste.note,
        bytes: &paste.bytes,
        extension: &paste.extension,
        original_name: original_name.as_deref(),
        heading: heading.as_deref(),
        directory: directory.as_deref(),
        name_prefix: name_prefix.as_deref(),
        policy: &policy,
    };
    Pasted {
        result: vault.attach(&request),
        evidence: evidence.is_some(),
    }
}

impl Shell {
    pub fn paste_clipboard(
        &mut self,
        editor: gpui::Entity<crate::editor::NoteEditor>,
        caret: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.spawn_in(window, async move |this, cx| {
            let image = focus_kit::clipboard::read_image(cx).await;
            let files = match &image {
                Ok(None) => focus_kit::clipboard::read_files(cx).await,
                _ => Ok(None),
            };
            let files = match files {
                Ok(files) => files,
                Err(error) => {
                    let _ = this.update(cx, |this, cx| {
                        this.notify_user(
                            focus_kit::Tone::Danger,
                            crate::errors::clipboard(&error),
                            cx,
                        )
                    });
                    return;
                }
            };
            if let Some(files) = files {
                let _ = this.update_in(cx, |this, window, cx| {
                    if files.refused > 0 {
                        this.notify_user(
                            focus_kit::Tone::Danger,
                            focus_i18n::t_args(
                                "ui-paste-files-refused",
                                &[("count", focus_i18n::Arg::Int(files.refused as i64))],
                            ),
                            cx,
                        );
                    }
                    this.drop_files(&files.paths, window, cx);
                });
                return;
            }
            let text = match &image {
                Ok(None) if caret => Some(focus_kit::clipboard::read_text(cx).await),
                _ => None,
            };
            let _ = this.update_in(cx, |this, window, cx| match (image, text) {
                (Ok(Some(image)), _) => this.attach_bytes(
                    image.bytes,
                    image.extension.to_string(),
                    None,
                    None,
                    None,
                    window,
                    cx,
                ),
                (Ok(None), Some(Ok(Some(text)))) => {
                    editor.update(cx, |editor, cx| editor.insert_at_cursor(&text, window, cx));
                }
                (Ok(None), Some(Ok(None))) => {}
                (Err(error), _) | (Ok(None), Some(Err(error))) => this.notify_user(
                    focus_kit::Tone::Danger,
                    crate::errors::clipboard(&error),
                    cx,
                ),
                (Ok(None), None) => {}
            });
        })
        .detach();
    }

    pub fn drop_files(&mut self, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        for path in paths {
            let path = path.clone();
            self.pending += 1;
            let read = cx.background_spawn({
                let path = path.clone();
                async move { read_dropped(&path) }
            });
            cx.spawn_in(window, async move |this, cx| {
                let result = read.await;
                let _ = this.update_in(cx, |this, window, cx| {
                    this.pending -= 1;
                    let shown = path.display().to_string();
                    match result {
                        Ok(bytes) => {
                            let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
                            let extension = path
                                .extension()
                                .map(|e| e.to_string_lossy().to_lowercase())
                                .unwrap_or_default();
                            this.attach_bytes(bytes, extension, name, None, None, window, cx);
                        }
                        Err(Dropped::Folder) => this.notify_user(
                            focus_kit::Tone::Danger,
                            focus_i18n::t_args(
                                "ui-attachment-folder",
                                &[("path", shown.as_str().into())],
                            ),
                            cx,
                        ),
                        Err(Dropped::NotAFile) => this.notify_user(
                            focus_kit::Tone::Danger,
                            focus_i18n::t_args(
                                "ui-attachment-not-file",
                                &[("path", shown.as_str().into())],
                            ),
                            cx,
                        ),
                        Err(Dropped::TooLarge) => this.notify_user(
                            focus_kit::Tone::Danger,
                            focus_i18n::t_args(
                                "ui-attachment-too-large",
                                &[
                                    ("path", shown.as_str().into()),
                                    (
                                        "limit",
                                        focus_i18n::format_bytes(MAX_DROPPED).as_str().into(),
                                    ),
                                ],
                            ),
                            cx,
                        ),
                        Err(Dropped::Io(error)) => this.notify_user(
                            focus_kit::Tone::Danger,
                            focus_i18n::t_args(
                                "errors-core-io",
                                &[
                                    ("path", shown.as_str().into()),
                                    ("detail", error.to_string().as_str().into()),
                                ],
                            ),
                            cx,
                        ),
                    }
                });
            })
            .detach();
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn attach_bytes(
        &mut self,
        bytes: Vec<u8>,
        extension: String,
        original_name: Option<String>,
        directory: Option<PathBuf>,
        name_prefix: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(library) = self.library.clone() else {
            return;
        };
        let Some(editor) = self.active_editor().cloned() else {
            self.notify_user(focus_kit::Tone::Warn, focus_i18n::t("ui-info-no-note"), cx);
            return;
        };
        let (note, heading, note_path) = {
            let editor = editor.read(cx);
            let line = editor.cursor(cx).line;
            let heading = editor
                .meta
                .headings
                .iter()
                .rev()
                .find(|h| h.line <= line)
                .map(|h| h.text.to_string());
            (editor.id, heading, editor.meta.path.to_path_buf())
        };
        let default_directory = {
            let configured = library.root().join(".obsidian").join("app.json").is_file();
            match self.prefs.read(cx).get("editor.attachments") {
                Some(crate::settings::schema::Value::Text(folder))
                    if !configured && !folder.trim().is_empty() =>
                {
                    Some(attachment_folder(&note_path, folder.trim()))
                }
                _ => None,
            }
        };
        let mut policy = self.store.settings.attachments.clone();
        policy.readable_names = self.prefs.read(cx).bool("editor.paste_names");
        let paste = Paste {
            note,
            engagements: self.evidence_engagements(cx),
            note_path,
            bytes,
            extension,
            original_name,
            heading,
            directory,
            default_directory,
            name_prefix,
            policy,
        };
        let task =
            cx.background_spawn(async move { save_paste(library.vault(), paste, now_unix()) });
        cx.spawn_in(window, async move |this, cx| {
            let Pasted { result, evidence } = task.await;
            let _ = this.update_in(cx, |this, window, cx| match result {
                Ok(saved) => {
                    editor.update(cx, |editor, cx| {
                        let outside = editor.view == ViewMode::Reading
                            || (editor.view == ViewMode::Live && editor.live.is_none());
                        if !outside {
                            editor.insert_block(&saved.link, window, cx);
                        } else if !(evidence
                            && editor.insert_in_section("Evidence", &saved.link, window, cx))
                        {
                            editor.append(&format!("\n\n{}\n", saved.link), window, cx);
                        }
                    });
                    let key = match (saved.reused, evidence) {
                        (true, _) => "ui-attachment-reused",
                        (false, true) => "ui-evidence-saved",
                        (false, false) => "ui-attachment-saved",
                    };
                    this.notify_user(
                        focus_kit::Tone::Ok,
                        focus_i18n::t_args(
                            key,
                            &[("path", saved.path.display().to_string().as_str().into())],
                        ),
                        cx,
                    );
                }
                Err(error) => {
                    this.notify_user(focus_kit::Tone::Danger, crate::errors::vault(&error), cx)
                }
            });
        })
        .detach();
    }
}

impl Shell {
    fn evidence_engagements(&self, cx: &gpui::App) -> Option<PathBuf> {
        self.ops.as_ref()?;
        let root = self.vault_root.as_ref()?;
        let engagements = self.engagements_dir(cx)?;
        engagements.strip_prefix(root).ok().map(Path::to_path_buf)
    }

    pub fn pick_attachment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = paths.await else {
                return;
            };
            let _ = this.update_in(cx, |this, window, cx| this.drop_files(&paths, window, cx));
        })
        .detach();
    }
}

const MAX_DROPPED: u64 = 100 * 1024 * 1024;

#[derive(Debug)]
enum Dropped {
    Folder,
    NotAFile,
    TooLarge,
    Io(std::io::Error),
}

fn read_dropped(path: &Path) -> Result<Vec<u8>, Dropped> {
    let meta = std::fs::metadata(path).map_err(Dropped::Io)?;
    if meta.is_dir() {
        return Err(Dropped::Folder);
    }
    if !meta.is_file() {
        return Err(Dropped::NotAFile);
    }
    if meta.len() > MAX_DROPPED {
        return Err(Dropped::TooLarge);
    }
    std::fs::read(path).map_err(Dropped::Io)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    #[test]
    fn a_dropped_file_is_checked_before_it_is_read() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/test-tmp/dropped");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let small = root.join("shot.png");
        std::fs::write(&small, [1u8, 2, 3]).unwrap();
        assert_eq!(super::read_dropped(&small).unwrap(), vec![1, 2, 3]);
        assert!(matches!(
            super::read_dropped(&root),
            Err(super::Dropped::Folder)
        ));
        let large = root.join("large.bin");
        std::fs::File::create(&large)
            .unwrap()
            .set_len(super::MAX_DROPPED + 1)
            .unwrap();
        assert!(
            matches!(super::read_dropped(&large), Err(super::Dropped::TooLarge)),
            "refused from its size, without reading it"
        );
    }

    fn evidence_vault(name: &str) -> (PathBuf, PathBuf, std::sync::Arc<focus_core::Vault>) {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../target/test-tmp")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        let (root, outside) = (dir.join("vault"), dir.join("outside"));
        for folder in [
            "Engagements/ACME/Findings",
            "Engagements/ACME/Hosts",
            "Engagements/Evil/Findings",
            "Notes",
            ".obsidian",
        ] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::create_dir_all(&outside).unwrap();
        for readme in ["Engagements/ACME/README.md", "Engagements/Evil/README.md"] {
            std::fs::write(root.join(readme), "---\ntype: lab\n---\n# Lab\n").unwrap();
        }
        let finding = "---\nid: F-001\n---\n# Weak password\n\n## Evidence\n\n## Impact\n";
        for note in [
            "Engagements/ACME/Findings/F-001-Weak password.md",
            "Engagements/Evil/Findings/F-001-Planted.md",
        ] {
            std::fs::write(root.join(note), finding).unwrap();
        }
        std::fs::write(
            root.join("Engagements/ACME/Hosts/srv-web.md"),
            "---\nip: 192.0.2.5\n---\n",
        )
        .unwrap();
        std::fs::write(root.join("Notes/Plain.md"), "# Plain\n").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, root.join("Engagements/Evil/Evidence")).unwrap();
        let vault = focus_core::Vault::open(
            &root,
            focus_core::OpenOptions {
                cache_dir: dir.join("cache"),
                ignore: Vec::new(),
                watch: false,
            },
        )
        .unwrap();
        (root, outside, vault)
    }

    fn paste(
        vault: &focus_core::Vault,
        note: &str,
        bytes: &[u8],
        original: Option<&str>,
    ) -> super::Paste {
        super::Paste {
            note: vault.note_by_path(Path::new(note)).unwrap(),
            note_path: PathBuf::from(note),
            bytes: bytes.to_vec(),
            extension: "png".into(),
            original_name: original.map(str::to_string),
            heading: Some("Evidence".into()),
            directory: None,
            default_directory: None,
            name_prefix: None,
            policy: focus_core::AttachmentPolicy::default(),
            engagements: Some(PathBuf::from("Engagements")),
        }
    }

    #[test]
    fn a_finding_keeps_its_evidence_in_its_own_folder() {
        let (root, _, vault) = evidence_vault("evidence-folder");
        let now = 1_765_000_000;
        let stamp = focus_ops::evidence::stamp(now);
        let finding = "Engagements/ACME/Findings/F-001-Weak password.md";
        let first = super::save_paste(&vault, paste(&vault, finding, b"\x89PNG one", None), now);
        assert!(first.evidence);
        let saved = first.result.unwrap();
        let folder = PathBuf::from("Engagements/ACME/Evidence/F-001-weak-password");
        assert_eq!(saved.path, folder.join(format!("{stamp}-01.png")));
        assert_eq!(saved.link, format!("![[{stamp}-01.png]]"));
        assert_eq!(
            std::fs::read(root.join(&saved.path)).unwrap(),
            b"\x89PNG one"
        );

        let dropped = super::save_paste(
            &vault,
            paste(
                &vault,
                finding,
                b"\x89PNG two",
                Some("/home/user/Burp Repeater.PNG"),
            ),
            now,
        )
        .result
        .unwrap();
        assert_eq!(
            dropped.path,
            folder.join(format!("{stamp}-02-burp-repeater.png")),
            "same second: the next number, the original name kept after the time"
        );
        let again = super::save_paste(
            &vault,
            paste(&vault, finding, b"\x89PNG one", None),
            now + 5,
        )
        .result
        .unwrap();
        assert!(
            again.reused && again.path == saved.path,
            "the same picture is not stored twice"
        );
    }

    #[test]
    fn other_notes_keep_the_usual_attachment_folder() {
        let (_, _, vault) = evidence_vault("evidence-other");
        for note in ["Notes/Plain.md", "Engagements/ACME/Hosts/srv-web.md"] {
            let pasted = super::save_paste(&vault, paste(&vault, note, b"\x89PNG", None), 0);
            assert!(!pasted.evidence, "{note}");
            let path = pasted.result.unwrap().path;
            assert!(
                !path.to_string_lossy().contains("Evidence"),
                "{note}: {path:?}"
            );
        }
        let finding = "Engagements/ACME/Findings/F-001-Weak password.md";
        let mut off = paste(&vault, finding, b"\x89PNG off", None);
        off.engagements = None;
        let pasted = super::save_paste(&vault, off, 0);
        assert!(!pasted.evidence, "Ops mode off");
        let mut chosen = paste(&vault, finding, b"\x89PNG chosen", None);
        chosen.directory = Some(PathBuf::from("Engagements/ACME/Evidence"));
        chosen.name_prefix = Some("2026-01-01-000000-192.0.2.5".into());
        let pasted = super::save_paste(&vault, chosen, 0);
        assert!(!pasted.evidence, "an explicit folder wins");
        assert_eq!(
            pasted.result.unwrap().path.parent(),
            Some(Path::new("Engagements/ACME/Evidence"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn evidence_never_follows_a_link_out_of_the_vault() {
        let (_, outside, vault) = evidence_vault("evidence-outside");
        let pasted = super::save_paste(
            &vault,
            paste(
                &vault,
                "Engagements/Evil/Findings/F-001-Planted.md",
                b"\x89PNG",
                None,
            ),
            0,
        );
        assert!(pasted.evidence);
        assert!(matches!(
            pasted.result,
            Err(focus_core::VaultError::OutsideVault(_))
        ));
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    }

    #[test]
    fn the_attachments_setting_is_relative_to_the_note_or_the_root() {
        let note = Path::new("Red Team/Kerberoasting.md");
        assert_eq!(
            super::attachment_folder(note, "./assets"),
            PathBuf::from("Red Team/assets")
        );
        assert_eq!(
            super::attachment_folder(note, "Attachments"),
            PathBuf::from("Attachments")
        );
        assert_eq!(
            super::attachment_folder(note, "/Media"),
            PathBuf::from("Media")
        );
    }
}
