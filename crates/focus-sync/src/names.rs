pub const COPY_MARK: &str = " (Sync conflict ";
const DEVICE_LIMIT: usize = 40;

pub fn copy_name(file_name: &str, device: Option<&str>, stamp: &str) -> String {
    let (stem, extension) = match file_name.rfind('.') {
        Some(at) if at > 0 => file_name.split_at(at),
        _ => (file_name, ""),
    };
    match device.and_then(clean_device) {
        Some(device) => format!("{stem}{COPY_MARK}{device} {stamp}){extension}"),
        None => format!("{stem}{COPY_MARK}{stamp}){extension}"),
    }
}

pub(crate) fn clean_device(text: &str) -> Option<String> {
    let kept: String = text
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                ' '
            }
        })
        .collect();
    let words: Vec<&str> = kept.split_whitespace().collect();
    let joined: String = words.join(" ").chars().take(DEVICE_LIMIT).collect();
    let joined = joined.trim().trim_matches('.').to_string();
    (!joined.is_empty()).then_some(joined)
}

pub fn device_name() -> String {
    hostname()
        .and_then(|name| clean_device(&name))
        .unwrap_or_else(|| "device".to_string())
}

#[cfg(unix)]
fn hostname() -> Option<String> {
    let mut buffer = [0u8; 256];
    // SAFETY: the buffer is valid for its whole length, and gethostname writes at most that.
    let status = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) };
    if status != 0 {
        return None;
    }
    let end = buffer.iter().position(|b| *b == 0).unwrap_or(buffer.len());
    let name = String::from_utf8_lossy(&buffer[..end]).into_owned();
    let short = name.split('.').next().unwrap_or_default().to_string();
    (!short.is_empty()).then_some(short)
}

#[cfg(not(unix))]
fn hostname() -> Option<String> {
    std::env::var("COMPUTERNAME")
        .ok()
        .filter(|name| !name.trim().is_empty())
}
