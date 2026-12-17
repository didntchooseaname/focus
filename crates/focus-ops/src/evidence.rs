use std::path::{Path, PathBuf};

use crate::fsutil;

const FINDINGS: &str = "Findings";
const EVIDENCE: &str = "Evidence";
const MAX_SLUG: usize = 64;
const MAX_ORIGINAL: usize = 40;

pub fn folder(engagements: &Path, note: &Path) -> Option<PathBuf> {
    let extension = note.extension()?.to_string_lossy().to_ascii_lowercase();
    let stem = note.file_stem()?.to_string_lossy();
    if extension != "md" || stem.starts_with('.') {
        return None;
    }
    let findings = note.parent()?;
    if findings.file_name()? != FINDINGS {
        return None;
    }
    let engagement = findings.parent()?;
    engagement.file_name()?;
    if engagement.parent()? != engagements {
        return None;
    }
    Some(engagement.join(EVIDENCE).join(slug(&stem)))
}

pub fn finding_folder(vault_root: &Path, engagements: &Path, note: &Path) -> Option<PathBuf> {
    let folder = folder(engagements, note)?;
    let engagement = folder.parent()?.parent()?;
    vault_root
        .join(engagement)
        .join("README.md")
        .is_file()
        .then_some(folder)
}

fn words(text: &str, limit: usize) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in text.chars() {
        if c.is_alphanumeric() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.extend(c.to_lowercase());
        } else {
            dash = true;
        }
        if out.len() >= limit {
            break;
        }
    }
    let mut cut = out.len().min(limit);
    while !out.is_char_boundary(cut) {
        cut -= 1;
    }
    out.truncate(cut);
    out.trim_end_matches('-').to_string()
}

pub fn slug(stem: &str) -> String {
    let id: String = stem
        .strip_prefix("F-")
        .map(|rest| rest.chars().take_while(char::is_ascii_digit).collect())
        .unwrap_or_default();
    if id.is_empty() {
        let plain = words(stem, MAX_SLUG);
        return if plain.is_empty() {
            "finding".to_string()
        } else {
            plain
        };
    }
    let prefix = format!("F-{id}");
    let rest = words(
        &stem[prefix.len()..],
        MAX_SLUG.saturating_sub(prefix.len() + 1),
    );
    if rest.is_empty() {
        prefix
    } else {
        format!("{prefix}-{rest}")
    }
}

pub fn stamp(unix_secs: i64) -> String {
    let (y, mo, d, h, mi, s) = fsutil::local_parts(unix_secs);
    format!("{y:04}-{mo:02}-{d:02}-{h:02}{mi:02}{s:02}")
}

pub fn names_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(std::result::Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

fn numbered(name: &str, stem: &str) -> bool {
    name.strip_prefix(stem)
        .is_some_and(|rest| rest.starts_with(['-', '.', ' ']))
}

pub fn file_name(
    unix_secs: i64,
    original: Option<&str>,
    extension: &str,
    existing: &[String],
) -> String {
    let extension: String = extension
        .trim_start_matches('.')
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(10)
        .collect::<String>()
        .to_ascii_lowercase();
    let extension = if extension.is_empty() {
        "bin".to_string()
    } else {
        extension
    };
    let suffix = original
        .map(|name| {
            let stem = Path::new(name)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            words(&stem, MAX_ORIGINAL)
        })
        .filter(|s| !s.is_empty())
        .map(|s| format!("-{s}"))
        .unwrap_or_default();
    let stamp = stamp(unix_secs);
    let n = (1..1000)
        .find(|n| {
            let stem = format!("{stamp}-{n:02}");
            !existing.iter().any(|name| numbered(name, &stem))
        })
        .unwrap_or(1000);
    format!("{stamp}-{n:02}{suffix}.{extension}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finding_gets_a_folder_in_the_evidence_of_its_engagement() {
        let engagements = Path::new("Engagements");
        assert_eq!(
            folder(
                engagements,
                Path::new(
                    "Engagements/Northwind internal/Findings/F-004-Intranet error page repeats a request parameter.md"
                )
            ),
            Some(PathBuf::from(
                "Engagements/Northwind internal/Evidence/F-004-intranet-error-page-repeats-a-request-parameter"
            ))
        );
        assert_eq!(
            folder(
                Path::new("Work/Ops"),
                Path::new("Work/Ops/ACME/Findings/Typed by hand.md")
            ),
            Some(PathBuf::from("Work/Ops/ACME/Evidence/typed-by-hand"))
        );
    }

    #[test]
    fn other_notes_get_no_evidence_folder() {
        let engagements = Path::new("Engagements");
        for note in [
            "Engagements/ACME/Hosts/srv-web.md",
            "Engagements/ACME/README.md",
            "Engagements/ACME/Journal.md",
            "Engagements/ACME/Findings/Sub/F-001-Deep.md",
            "Engagements/Findings/F-001-Loose.md",
            "Other/ACME/Findings/F-001-Elsewhere.md",
            "Findings/F-001-At the root.md",
            "Engagements/ACME/Findings/F-001-Picture.png",
            "Engagements/ACME/Findings/.hidden.md",
            "Method/Writing a finding.md",
        ] {
            assert_eq!(folder(engagements, Path::new(note)), None, "{note}");
        }
    }

    #[test]
    fn the_folder_needs_a_real_engagement() {
        let root = fsutil::test_dir("evidence-engagement");
        let note = Path::new("Engagements/ACME/Findings/F-001-Weak password.md");
        std::fs::create_dir_all(root.join("Engagements/ACME/Findings")).unwrap();
        assert_eq!(
            finding_folder(&root, Path::new("Engagements"), note),
            None,
            "a folder without README.md is not an engagement"
        );
        std::fs::write(
            root.join("Engagements/ACME/README.md"),
            "---\ntype: lab\n---\n",
        )
        .unwrap();
        assert_eq!(
            finding_folder(&root, Path::new("Engagements"), note),
            Some(PathBuf::from(
                "Engagements/ACME/Evidence/F-001-weak-password"
            ))
        );
    }

    #[test]
    fn slugs_keep_the_identifier_and_stay_short() {
        assert_eq!(
            slug("F-012-SQL injection: login form"),
            "F-012-sql-injection-login-form"
        );
        assert_eq!(slug("F-003"), "F-003");
        assert_eq!(slug("Contrôle d'accès"), "contrôle-d-accès");
        assert_eq!(slug("!!!"), "finding");
        let long = slug(&format!("F-001-{}", "word ".repeat(40)));
        assert!(
            long.len() <= MAX_SLUG && long.starts_with("F-001-word-"),
            "{long}"
        );
        assert!(!long.ends_with('-'));
        let wide = slug(&"\u{6f0f}\u{6d1e}".repeat(40));
        assert!(wide.len() <= MAX_SLUG && !wide.is_empty());
    }

    #[test]
    fn names_sort_by_time_and_never_collide() {
        let unix = 1_765_000_000;
        let stamp = stamp(unix);
        assert_eq!(stamp.len(), "2025-12-06-054640".len());
        let none: Vec<String> = Vec::new();
        assert_eq!(
            file_name(unix, None, "PNG", &none),
            format!("{stamp}-01.png")
        );
        let first = format!("{stamp}-01.png");
        assert_eq!(
            file_name(unix, None, "png", std::slice::from_ref(&first)),
            format!("{stamp}-02.png")
        );
        let second = file_name(
            unix,
            Some("../Burp Repeater (2).PNG"),
            ".png",
            std::slice::from_ref(&first),
        );
        assert_eq!(second, format!("{stamp}-02-burp-repeater-2.png"));
        assert_eq!(
            file_name(unix, None, "jpg", &[first.clone(), second.clone()]),
            format!("{stamp}-03.jpg")
        );
        assert_eq!(
            file_name(unix, None, "png", &[format!("{stamp}-010.png")]),
            format!("{stamp}-01.png")
        );
        assert_eq!(
            file_name(unix, Some("..."), "", &none),
            format!("{stamp}-01.bin")
        );
        assert_eq!(
            file_name(unix, None, "p/n\\g", &none),
            format!("{stamp}-01.png")
        );
        let earlier = file_name(unix - 1, None, "png", &none);
        let later = file_name(unix + 61, None, "png", &none);
        let mut names = vec![
            later.clone(),
            second.clone(),
            first.clone(),
            earlier.clone(),
        ];
        names.sort();
        assert_eq!(names, [earlier, first.clone(), second, later]);
        let dir = fsutil::test_dir("evidence-names");
        std::fs::write(dir.join(&first), b"x").unwrap();
        assert_eq!(names_in(&dir), std::slice::from_ref(&first));
        assert!(names_in(&dir.join("absent")).is_empty());
    }
}
