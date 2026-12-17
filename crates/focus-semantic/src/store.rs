use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(crate) const FILE_NAME: &str = "meaning.bin";
const MAGIC: &[u8; 4] = b"FCSM";
const VERSION: u32 = 1;
const QUANTA: f32 = 127.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stamp {
    pub size: u64,
    pub modified: SystemTime,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Passage {
    pub start: u32,
    pub end: u32,
    pub scale: f32,
    pub values: Box<[i8]>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entry {
    pub stamp: Stamp,
    pub hash: u64,
    pub passages: Vec<Passage>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Store {
    pub model: String,
    pub dimensions: usize,
    pub entries: HashMap<String, Entry>,
}

pub(crate) fn content_hash(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

pub(crate) fn normalized(vector: &[f32]) -> Option<Vec<f32>> {
    let norm = vector.iter().map(|x| x * x).sum::<f32>().sqrt();
    (norm.is_finite() && norm > f32::EPSILON).then(|| vector.iter().map(|x| x / norm).collect())
}

pub(crate) fn quantize(vector: &[f32]) -> Option<(f32, Box<[i8]>)> {
    let unit = normalized(vector)?;
    let peak = unit.iter().fold(0f32, |m, x| m.max(x.abs()));
    let scale = peak / QUANTA;
    let values = unit
        .iter()
        .map(|x| (x / scale).round().clamp(-QUANTA, QUANTA) as i8)
        .collect();
    Some((scale, values))
}

impl Passage {
    pub fn score(&self, query: &[f32]) -> f32 {
        let dot: f32 = self
            .values
            .iter()
            .zip(query)
            .map(|(v, q)| f32::from(*v) * q)
            .sum();
        dot * self.scale
    }
}

impl Store {
    pub fn new(model: &str) -> Store {
        Store {
            model: model.to_string(),
            ..Store::default()
        }
    }

    pub fn passages(&self) -> usize {
        self.entries.values().map(|e| e.passages.len()).sum()
    }

    pub fn read(path: &Path, root: &Path, model: &str) -> Option<Store> {
        let bytes = std::fs::read(path).ok()?;
        let mut r = Reader {
            buf: &bytes,
            pos: 0,
        };
        if r.take(4)? != MAGIC || r.u32()? != VERSION || r.str()? != root.to_string_lossy() {
            return None;
        }
        if r.str()? != model {
            return None;
        }
        let dimensions = r.u32()? as usize;
        let count = r.count(36)?;
        let mut entries = HashMap::with_capacity(count);
        for _ in 0..count {
            let key = r.str()?;
            let size = r.u64()?;
            let secs = r.u64()?;
            let nanos = r.u32()?;
            let modified = UNIX_EPOCH.checked_add(Duration::new(secs, nanos))?;
            let hash = r.u64()?;
            let passages = r.count(12 + dimensions)?;
            let mut list = Vec::with_capacity(passages);
            for _ in 0..passages {
                let start = r.u32()?;
                let end = r.u32()?;
                let scale = f32::from_le_bytes(r.take(4)?.try_into().ok()?);
                if !scale.is_finite() || start > end {
                    return None;
                }
                let values = r.take(dimensions)?.iter().map(|b| *b as i8).collect();
                list.push(Passage {
                    start,
                    end,
                    scale,
                    values,
                });
            }
            entries.insert(
                key,
                Entry {
                    stamp: Stamp { size, modified },
                    hash,
                    passages: list,
                },
            );
        }
        (r.pos == bytes.len()).then(|| Store {
            model: model.to_string(),
            dimensions,
            entries,
        })
    }

    fn encode(&self, root: &Path) -> Vec<u8> {
        let mut out = Vec::with_capacity(64 + self.passages() * (12 + self.dimensions));
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&VERSION.to_le_bytes());
        put_str(&mut out, &root.to_string_lossy());
        put_str(&mut out, &self.model);
        out.extend_from_slice(&(self.dimensions as u32).to_le_bytes());
        let mut keys: Vec<&String> = self.entries.keys().collect();
        keys.sort();
        out.extend_from_slice(&(keys.len() as u32).to_le_bytes());
        for key in keys {
            let entry = &self.entries[key];
            put_str(&mut out, key);
            out.extend_from_slice(&entry.stamp.size.to_le_bytes());
            let time = entry
                .stamp
                .modified
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            out.extend_from_slice(&time.as_secs().to_le_bytes());
            out.extend_from_slice(&time.subsec_nanos().to_le_bytes());
            out.extend_from_slice(&entry.hash.to_le_bytes());
            out.extend_from_slice(&(entry.passages.len() as u32).to_le_bytes());
            for passage in &entry.passages {
                out.extend_from_slice(&passage.start.to_le_bytes());
                out.extend_from_slice(&passage.end.to_le_bytes());
                out.extend_from_slice(&passage.scale.to_le_bytes());
                out.extend(passage.values.iter().map(|v| *v as u8));
            }
        }
        out
    }

    pub fn write(&self, path: &Path, root: &Path) -> std::io::Result<()> {
        static WRITES: AtomicU64 = AtomicU64::new(0);
        let dir = path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir)?;
        let tmp = path.with_extension(format!(
            "tmp{}-{}",
            std::process::id(),
            WRITES.fetch_add(1, Ordering::Relaxed)
        ));
        let bytes = self.encode(root);
        let written = (|| -> std::io::Result<()> {
            let mut file = std::fs::File::create(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_data()
        })()
        .and_then(|()| std::fs::rename(&tmp, path));
        if written.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        written
    }
}

fn put_str(out: &mut Vec<u8>, text: &str) {
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let slice = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(slice)
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn str(&mut self) -> Option<String> {
        let n = self.u32()? as usize;
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }
    fn count(&mut self, min_size: usize) -> Option<usize> {
        let n = self.u32()? as usize;
        (n.saturating_mul(min_size) <= self.buf.len() - self.pos).then_some(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/focus-semantic-tests/store")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample() -> Store {
        let mut store = Store::new("nomic-embed-text");
        store.dimensions = 3;
        let (scale, values) = quantize(&[3.0, 4.0, 0.0]).unwrap();
        store.entries.insert(
            "Notes/a.md".into(),
            Entry {
                stamp: Stamp {
                    size: 42,
                    modified: UNIX_EPOCH + Duration::new(1_700_000_000, 123),
                },
                hash: content_hash("a"),
                passages: vec![Passage {
                    start: 2,
                    end: 7,
                    scale,
                    values,
                }],
            },
        );
        store
    }

    #[test]
    fn a_store_reads_back_what_it_wrote() {
        let dir = scratch("round-trip");
        let path = dir.join(FILE_NAME);
        let root = Path::new("/vaults/demo");
        let store = sample();
        store.write(&path, root).unwrap();
        assert_eq!(Store::read(&path, root, "nomic-embed-text"), Some(store));
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name() != FILE_NAME)
            .collect();
        assert!(leftovers.is_empty());
    }

    #[test]
    fn another_model_another_vault_or_a_damaged_file_reads_as_nothing() {
        let dir = scratch("refused");
        let path = dir.join(FILE_NAME);
        let root = Path::new("/vaults/demo");
        sample().write(&path, root).unwrap();
        assert!(Store::read(&path, root, "mxbai-embed-large").is_none());
        assert!(Store::read(&path, Path::new("/vaults/other"), "nomic-embed-text").is_none());
        let bytes = std::fs::read(&path).unwrap();
        for cut in [3, 20, bytes.len() - 1] {
            std::fs::write(&path, &bytes[..cut]).unwrap();
            assert!(
                Store::read(&path, root, "nomic-embed-text").is_none(),
                "{cut}"
            );
        }
        let mut longer = bytes.clone();
        longer.push(0);
        std::fs::write(&path, &longer).unwrap();
        assert!(Store::read(&path, root, "nomic-embed-text").is_none());
        assert!(Store::read(&dir.join("missing.bin"), root, "nomic-embed-text").is_none());
    }

    #[test]
    fn quantized_scores_stay_close_to_the_cosine() {
        let a = [0.3, -0.7, 0.2, 0.9, -0.1];
        let b = [0.25, -0.5, 0.4, 0.8, 0.3];
        let (unit_a, unit_b) = (normalized(&a).unwrap(), normalized(&b).unwrap());
        let cosine: f32 = unit_a.iter().zip(&unit_b).map(|(x, y)| x * y).sum();
        let (scale, values) = quantize(&a).unwrap();
        let passage = Passage {
            start: 0,
            end: 0,
            scale,
            values,
        };
        assert!((passage.score(&unit_b) - cosine).abs() < 0.01);
        assert!((passage.score(&unit_a) - 1.0).abs() < 0.01);
        assert!(quantize(&[0.0, 0.0]).is_none());
        assert!(normalized(&[f32::NAN, 1.0]).is_none());
    }

    #[test]
    fn the_content_hash_changes_with_the_text() {
        assert_eq!(content_hash("abc"), content_hash("abc"));
        assert_ne!(content_hash("abc"), content_hash("abd"));
    }
}
