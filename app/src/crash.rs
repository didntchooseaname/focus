use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const KEPT_BYTES: u64 = 256 * 1024;

pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        record(&log_path(), &report(info));
        previous(info);
    }));
}

pub fn log_path() -> PathBuf {
    focus_core::settings::data_dir().join("crash.log")
}

pub fn unseen() -> Option<PathBuf> {
    let log = log_path();
    unseen_in(&log, &log.with_extension("seen")).then_some(log)
}

fn unseen_in(log: &Path, seen: &Path) -> bool {
    let Ok(written) = fs::metadata(log).and_then(|m| m.modified()) else {
        return false;
    };
    let stamp = written
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos())
        .to_string();
    if fs::read_to_string(seen).is_ok_and(|text| text == stamp) {
        return false;
    }
    let _ = fs::write(seen, stamp);
    true
}

fn report(info: &std::panic::PanicHookInfo<'_>) -> String {
    let thread = std::thread::current();
    format!(
        "{} focus {} ({} {})\nthread '{}' {info}\n{}\n\n",
        jiff::ZonedDateTime::now().strftime("%Y-%m-%d %H:%M:%S %:z"),
        env!("FOCUS_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        thread.name().unwrap_or("unnamed"),
        std::backtrace::Backtrace::force_capture(),
    )
}

fn record(path: &Path, report: &str) {
    if let Some(folder) = path.parent() {
        let _ = fs::create_dir_all(folder);
    }
    let restart = fs::metadata(path).is_ok_and(|m| m.len() > KEPT_BYTES);
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(!restart)
        .truncate(restart)
        .open(path);
    if let Ok(mut file) = file {
        let _ = file.write_all(report.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_is_kept_and_announced_once() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/test-tmp/crash-log");
        let _ = fs::remove_dir_all(&dir);
        let (log, seen) = (dir.join("crash.log"), dir.join("crash.seen"));
        assert!(!unseen_in(&log, &seen));
        record(&log, "first\n");
        record(&log, "second\n");
        assert_eq!(fs::read_to_string(&log).unwrap(), "first\nsecond\n");
        assert!(unseen_in(&log, &seen));
        assert!(!unseen_in(&log, &seen));
        fs::write(&log, "x".repeat(KEPT_BYTES as usize + 1)).unwrap();
        record(&log, "third\n");
        assert_eq!(fs::read_to_string(&log).unwrap(), "third\n");
    }
}
