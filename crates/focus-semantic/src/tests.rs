use super::*;
use focus_core::OpenOptions;
use std::io::{Read as _, Write as _};
use std::sync::atomic::AtomicUsize;

const CONCEPTS: [&[&str]; 4] = [
    &["cat", "cats", "feline", "kitten", "pet", "pets", "purr"],
    &["tax", "taxes", "invoice", "money", "budget", "spending"],
    &["kerberos", "ticket", "tickets", "password", "credential"],
    &["rain", "storm", "weather", "forecast", "sunny"],
];

fn concept_vector(text: &str) -> Vec<f32> {
    let mut vector = vec![0.0f32; CONCEPTS.len() + 1];
    vector[CONCEPTS.len()] = 0.05;
    for word in text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        for (axis, words) in CONCEPTS.iter().enumerate() {
            if words.contains(&word) {
                vector[axis] += 1.0;
            }
        }
    }
    vector
}

struct Fake {
    model: String,
    texts: Mutex<Vec<String>>,
    calls: AtomicUsize,
    down: AtomicBool,
    delay: Duration,
}

impl Fake {
    fn new(model: &str) -> Arc<Fake> {
        Fake::slow(model, Duration::ZERO)
    }

    fn slow(model: &str, delay: Duration) -> Arc<Fake> {
        Arc::new(Fake {
            model: model.to_string(),
            texts: Mutex::new(Vec::new()),
            calls: AtomicUsize::new(0),
            down: AtomicBool::new(false),
            delay,
        })
    }

    fn documents(&self) -> Vec<String> {
        self.texts.lock().clone()
    }
}

impl Embed for Fake {
    fn model(&self) -> &str {
        &self.model
    }

    fn embed(
        &self,
        texts: &[String],
        purpose: Purpose,
        cancel: &Cancel,
    ) -> Result<Vec<Vec<f32>>, Error> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        std::thread::sleep(self.delay);
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        if self.down.load(Ordering::Relaxed) {
            return Err(Error::Network("connection refused".into()));
        }
        if purpose == Purpose::Document {
            self.texts.lock().extend(texts.iter().cloned());
        }
        Ok(texts.iter().map(|t| concept_vector(t)).collect())
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/focus-semantic-tests")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("vault")).unwrap();
    dir
}

fn put(dir: &Path, relative: &str, content: &str) {
    let path = dir.join("vault").join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

fn open_vault(dir: &Path) -> Arc<Vault> {
    Vault::open(
        &dir.join("vault"),
        OpenOptions {
            cache_dir: dir.join("cache"),
            ignore: Vec::new(),
            watch: false,
        },
    )
    .unwrap()
}

fn start(dir: &Path, vault: &Arc<Vault>, embed: Arc<dyn Embed>) -> Arc<SemanticIndex> {
    SemanticIndex::start(vault.clone(), &dir.join("cache"), embed).unwrap()
}

fn wait_for(index: &SemanticIndex, wanted: impl Fn(&Status) -> bool) -> Status {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        let status = index.status();
        if wanted(&status) {
            return status;
        }
        assert!(Instant::now() < until, "the status stayed {status:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn ready(index: &SemanticIndex) {
    wait_for(index, |s| *s == Status::Ready);
}

fn titles(vault: &Vault, hits: &[Hit]) -> Vec<String> {
    hits.iter()
        .map(|h| {
            vault
                .note(h.note)
                .unwrap()
                .path
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

fn files_under(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path.strip_prefix(root).unwrap().to_path_buf());
            }
        }
    }
    out.sort();
    out
}

fn sample_vault(dir: &Path) {
    put(
        dir,
        "Home/Pets.md",
        "# Pets\n\nThe weather was fine today.\n\n## Evening\n\nMy cat sat on the window and began to purr.\n",
    );
    put(
        dir,
        "Money/Taxes.md",
        "# Taxes\n\nSend the invoice before the end of the month.\n",
    );
    put(
        dir,
        "Lab/Kerberos.md",
        "---\ntags: [ad]\n---\n# Kerberos\n\nAsk the KDC for a ticket with the password hash.\n",
    );
}

#[test]
fn notes_are_found_by_meaning_with_their_best_passage() {
    let dir = scratch("meaning");
    sample_vault(&dir);
    let vault = open_vault(&dir);
    let fake = Fake::new("fake-embed");
    let index = start(&dir, &vault, fake.clone());
    ready(&index);
    assert_eq!(
        index.counts(),
        Counts {
            notes: 3,
            passages: 4
        }
    );
    let hits = index
        .search("a feline companion", 10, &Cancel::new())
        .unwrap();
    assert_eq!(titles(&vault, &hits)[0], "Home/Pets.md");
    assert_eq!(hits[0].line, 4, "the passage under Evening");
    assert_eq!(
        hits[0].snippet, "My cat sat on the window and began to purr.",
        "the heading above the passage is left out of the snippet"
    );
    assert!(hits[0].score > hits.get(1).map_or(0.0, |h| h.score));
    let money = index
        .search("how much did I spend, my budget", 1, &Cancel::new())
        .unwrap();
    assert_eq!(titles(&vault, &money), ["Money/Taxes.md"]);
    let calls = fake.calls.load(Ordering::Relaxed);
    index
        .search("how much did I spend, my budget", 1, &Cancel::new())
        .unwrap();
    assert_eq!(
        fake.calls.load(Ordering::Relaxed),
        calls,
        "the last query vector is kept"
    );
    assert!(index.search("  ", 5, &Cancel::new()).unwrap().is_empty());
}

#[test]
fn the_index_is_kept_in_the_cache_and_only_changed_notes_are_embedded_again() {
    let dir = scratch("incremental");
    sample_vault(&dir);
    put(&dir, "Weather.md", "Rain and a storm in the forecast.\n");
    let before = files_under(&dir.join("vault"));
    let vault = open_vault(&dir);
    let first = Fake::new("fake-embed");
    let index = start(&dir, &vault, first.clone());
    ready(&index);
    assert!(index.stop_and_wait(Duration::from_secs(5)));
    assert_eq!(index.status(), Status::Stopped);
    assert!(dir.join("cache").join(store::FILE_NAME).is_file());
    assert_eq!(
        files_under(&dir.join("vault")),
        before,
        "nothing is written in the vault"
    );
    assert_eq!(first.documents().len(), 5);

    put(
        &dir,
        "Money/Taxes.md",
        "# Taxes\n\nThe budget for this year, and the money spent.\n",
    );
    std::fs::remove_file(dir.join("vault/Lab/Kerberos.md")).unwrap();
    let touched = std::fs::File::options()
        .append(true)
        .open(dir.join("vault/Weather.md"))
        .unwrap();
    touched
        .set_modified(std::time::SystemTime::now() + Duration::from_secs(5))
        .unwrap();
    drop(touched);

    let vault = open_vault(&dir);
    let second = Fake::new("fake-embed");
    let index = start(&dir, &vault, second.clone());
    ready(&index);
    assert_eq!(
        second.documents(),
        ["Taxes\nThe budget for this year, and the money spent."],
        "only the changed note"
    );
    assert_eq!(index.counts().notes, 3);
    let hits = index
        .search("ticket password credential", 10, &Cancel::new())
        .unwrap();
    assert!(
        !titles(&vault, &hits).contains(&"Lab/Kerberos.md".to_string()),
        "a deleted note is dropped"
    );
    assert_eq!(
        titles(&vault, &index.search("budget", 1, &Cancel::new()).unwrap()),
        ["Money/Taxes.md"]
    );
    assert!(index.stop_and_wait(Duration::from_secs(5)));

    let third = Fake::new("fake-embed");
    let index = start(&dir, &open_vault(&dir), third.clone());
    ready(&index);
    assert!(third.documents().is_empty(), "{:?}", third.documents());
}

#[test]
fn another_model_embeds_the_whole_vault_again() {
    let dir = scratch("model");
    sample_vault(&dir);
    let vault = open_vault(&dir);
    let index = start(&dir, &vault, Fake::new("model-a"));
    ready(&index);
    assert!(index.stop_and_wait(Duration::from_secs(5)));
    let other = Fake::new("model-b");
    let index = start(&dir, &vault, other.clone());
    ready(&index);
    assert_eq!(other.documents().len(), 4);
    assert_eq!(index.model(), "model-b");
}

#[test]
fn changes_in_the_vault_are_embedded_after_a_nudge() {
    let dir = scratch("nudge");
    sample_vault(&dir);
    let vault = open_vault(&dir);
    let fake = Fake::new("fake-embed");
    let index = start(&dir, &vault, fake.clone());
    ready(&index);
    let generation = index.generation();
    let id = vault.note_by_path(Path::new("Money/Taxes.md")).unwrap();
    vault
        .write(id, "# Taxes\n\nA kitten is a small cat.\n", None)
        .unwrap();
    vault
        .create_note(Path::new("Forecast.md"), "Sunny, then rain.\n")
        .unwrap();
    index.notes_changed();
    let until = Instant::now() + Duration::from_secs(20);
    while fake.documents().len() < 6 {
        assert!(Instant::now() < until, "{:?}", fake.documents());
        std::thread::sleep(Duration::from_millis(10));
    }
    ready(&index);
    assert!(index.generation() > generation);
    let hits = index.search("feline", 2, &Cancel::new()).unwrap();
    let mut found = titles(&vault, &hits);
    found.sort();
    assert_eq!(found, ["Home/Pets.md", "Money/Taxes.md"]);
}

#[test]
fn a_server_that_does_not_answer_is_reported_and_tried_again() {
    let dir = scratch("down");
    sample_vault(&dir);
    let vault = open_vault(&dir);
    let fake = Fake::new("fake-embed");
    fake.down.store(true, Ordering::Relaxed);
    let index = start(&dir, &vault, fake.clone());
    assert_eq!(
        wait_for(&index, |s| matches!(s, Status::Failed(_))),
        Status::Failed(Failure::Unreachable)
    );
    assert_eq!(
        index.search("cat", 5, &Cancel::new()),
        Err(Failure::Unreachable)
    );
    fake.down.store(false, Ordering::Relaxed);
    index.retry();
    ready(&index);
    assert_eq!(index.counts().notes, 3);
}

#[test]
fn closing_stops_the_indexing_promptly_and_keeps_what_was_done() {
    let dir = scratch("stop");
    for i in 0..200 {
        put(
            &dir,
            &format!("n{i:03}.md"),
            &format!("Note {i} about a cat.\n"),
        );
    }
    let vault = open_vault(&dir);
    let fake = Fake::slow("fake-embed", Duration::from_millis(40));
    let index = start(&dir, &vault, fake.clone());
    wait_for(
        &index,
        |s| matches!(s, Status::Indexing { done, .. } if *done >= BATCH),
    );
    let asked = Instant::now();
    assert!(index.stop_and_wait(Duration::from_secs(5)));
    assert!(
        asked.elapsed() < Duration::from_secs(2),
        "{:?}",
        asked.elapsed()
    );
    assert_eq!(index.status(), Status::Stopped);
    let kept = Store::read(
        &dir.join("cache").join(store::FILE_NAME),
        vault.root(),
        "fake-embed",
    )
    .unwrap();
    assert!(!kept.entries.is_empty() && kept.entries.len() < 200);
}

fn serve_embeddings(listener: std::net::TcpListener, served: Arc<AtomicUsize>) {
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { return };
        let mut data = Vec::new();
        let mut buffer = [0u8; 8192];
        let body = loop {
            let Ok(n) = stream.read(&mut buffer) else {
                break None;
            };
            if n == 0 {
                break None;
            }
            data.extend_from_slice(&buffer[..n]);
            let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") else {
                continue;
            };
            let head = String::from_utf8_lossy(&data[..end]).to_ascii_lowercase();
            let length: usize = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
            if data.len() >= end + 4 + length {
                break Some(data[end + 4..end + 4 + length].to_vec());
            }
        };
        let Some(body) = body else { continue };
        let request: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let data: Vec<serde_json::Value> = request["input"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(index, text)| {
                serde_json::json!({
                    "object": "embedding",
                    "index": index,
                    "embedding": concept_vector(text.as_str().unwrap()),
                })
            })
            .collect();
        served.fetch_add(1, Ordering::Relaxed);
        let reply = serde_json::json!({ "object": "list", "data": data }).to_string();
        let _ = stream.write_all(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            )
            .as_bytes(),
        );
    }
}

#[test]
fn the_whole_flow_runs_against_a_local_server() {
    let dir = scratch("http");
    sample_vault(&dir);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let served = Arc::new(AtomicUsize::new(0));
    let counter = served.clone();
    std::thread::spawn(move || serve_embeddings(listener, counter));
    let embedder = Arc::new(Embedder::local(&url, "nomic-embed-text").unwrap());
    let vault = open_vault(&dir);
    let index = start(&dir, &vault, embedder);
    ready(&index);
    assert_eq!(
        served.load(Ordering::Relaxed),
        1,
        "one batch for four passages"
    );
    let hits = index
        .search("where does the kitten sleep", 3, &Cancel::new())
        .unwrap();
    assert_eq!(titles(&vault, &hits)[0], "Home/Pets.md");
}

#[test]
fn a_snippet_skips_the_leading_heading_unless_it_is_all_there_is() {
    let text = "# Title\n\n## Evening\nMy cat sat\non the window.\n\n## Empty\n";
    assert_eq!(snippet(text, 2, 4), "My cat sat on the window.");
    assert_eq!(snippet(text, 6, 6), "Empty");
    let long = format!("## Long\n{}\n", "word ".repeat(200));
    let cut = snippet(&long, 0, 1);
    assert!(cut.chars().count() <= SNIPPET_CHARS + 4, "{}", cut.len());
    assert!(cut.starts_with("word word"));
}
