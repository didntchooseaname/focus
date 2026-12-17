use std::net::IpAddr;

use serde_json::{Value, json};

use crate::{ApiKey, Cancel, Config, Error, Provider, transport, wire};

pub const DEFAULT_BASE_URL: &str = "http://127.0.0.1:11434/v1";
pub const DEFAULT_MODEL: &str = "nomic-embed-text";

const TIMEOUT_SECS: u32 = 120;
const MAX_RESPONSE: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Document,
    Query,
}

#[derive(Debug, Clone)]
pub struct Embedder {
    config: Config,
}

pub fn is_loopback(base_url: &str) -> bool {
    authority(base_url)
        .and_then(host)
        .is_some_and(loopback_host)
}

fn authority(url: &str) -> Option<&str> {
    let url = url.trim();
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    Some(&rest[..end])
}

fn host(authority: &str) -> Option<&str> {
    if authority.is_empty()
        || authority.contains(['@', '\\', '%'])
        || authority
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    if let Some(inner) = authority.strip_prefix('[') {
        let (host, after) = inner.split_once(']')?;
        let port_fits = after.is_empty() || after.strip_prefix(':').is_some_and(port);
        return port_fits.then_some(host);
    }
    match authority.split_once(':') {
        Some((host, number)) => port(number).then_some(host),
        None => Some(authority),
    }
}

fn port(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit()) && text.parse::<u16>().is_ok_and(|p| p > 0)
}

fn loopback_host(host: &str) -> bool {
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(address)) => address.is_loopback(),
        Ok(IpAddr::V6(address)) => {
            address.is_loopback() || address.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
        }
        Err(_) => false,
    }
}

fn prefix(model: &str, purpose: Purpose) -> &'static str {
    if !model.to_ascii_lowercase().contains("nomic-embed") {
        return "";
    }
    match purpose {
        Purpose::Document => "search_document: ",
        Purpose::Query => "search_query: ",
    }
}

impl Embedder {
    pub fn local(base_url: &str, model: &str) -> Option<Embedder> {
        if !is_loopback(base_url) || model.trim().is_empty() {
            return None;
        }
        let mut config = Config::for_provider(Provider::Compatible, ApiKey::new(""));
        config.base_url = base_url.trim().trim_end_matches('/').to_string();
        config.model = model.trim().to_string();
        config.timeout_secs = TIMEOUT_SECS;
        Some(Embedder { config })
    }

    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    pub fn model(&self) -> &str {
        &self.config.model
    }

    pub fn embed(
        &self,
        texts: &[String],
        purpose: Purpose,
        cancel: &Cancel,
    ) -> Result<Vec<Vec<f32>>, Error> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let lead = prefix(&self.config.model, purpose);
        let input: Vec<String> = texts.iter().map(|text| format!("{lead}{text}")).collect();
        let body = json!({ "model": self.config.model, "input": input }).to_string();
        let url = transport::join(&self.config.base_url, "/embeddings");
        let mut response = transport::start_local(&self.config, &url, body, cancel)?;
        let text = response.read_all(cancel, MAX_RESPONSE)?;
        if !(200..300).contains(&response.status) {
            return Err(wire::status_error(
                response.status,
                response.retry_after,
                &text,
            ));
        }
        parse(&text, texts.len())
    }
}

fn unreadable(detail: &str) -> Error {
    Error::Protocol(format!("embeddings: {detail}"))
}

pub(crate) fn parse(text: &str, expected: usize) -> Result<Vec<Vec<f32>>, Error> {
    let value: Value = serde_json::from_str(text).map_err(|e| unreadable(&e.to_string()))?;
    let data = value
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| unreadable("missing `data` field"))?;
    let mut rows: Vec<(usize, Vec<f32>)> = Vec::with_capacity(data.len());
    for (position, item) in data.iter().enumerate() {
        let index = item
            .get("index")
            .and_then(Value::as_u64)
            .map_or(position, |i| i as usize);
        let vector = item
            .get("embedding")
            .and_then(Value::as_array)
            .ok_or_else(|| unreadable("an item has no `embedding` list"))?
            .iter()
            .map(|x| x.as_f64().map(|x| x as f32))
            .collect::<Option<Vec<f32>>>()
            .ok_or_else(|| unreadable("an embedding holds something other than numbers"))?;
        rows.push((index, vector));
    }
    rows.sort_by_key(|(index, _)| *index);
    let in_order = rows.iter().enumerate().all(|(i, (index, _))| i == *index);
    if rows.len() != expected || !in_order {
        return Err(unreadable(&format!(
            "{} vectors for {expected} texts",
            rows.len()
        )));
    }
    let dimensions = rows.first().map_or(0, |(_, v)| v.len());
    let consistent = rows
        .iter()
        .all(|(_, v)| v.len() == dimensions && v.iter().all(|x| x.is_finite()));
    if dimensions == 0 || !consistent {
        return Err(unreadable("vectors of unequal or empty length"));
    }
    Ok(rows.into_iter().map(|(_, v)| v).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testserver::{Reply, Server};

    fn embedder(server: &Server, model: &str) -> Embedder {
        Embedder::local(&format!("{}/v1", server.url), model).expect("a loopback address")
    }

    #[test]
    fn only_addresses_of_this_machine_are_loopback() {
        for local in [
            "http://127.0.0.1:11434/v1",
            "http://127.0.0.1",
            "http://127.8.9.10:80/v1/",
            "https://localhost:1234/v1",
            "http://LOCALHOST:8080",
            "http://[::1]:11434/v1",
            "http://[::1]",
            "http://[::ffff:127.0.0.1]:11434",
            " http://localhost:11434/v1?x=1 ",
        ] {
            assert!(is_loopback(local), "{local}");
        }
        for remote in [
            "http://192.168.1.10:11434/v1",
            "http://10.0.0.1",
            "https://api.openai.com/v1",
            "http://localhost.example.com:11434",
            "http://127.0.0.1.nip.io/v1",
            "http://127.0.0.1@example.com/v1",
            "http://user:pass@localhost/v1",
            "http://example.com#@127.0.0.1",
            "http://[::ffff:8.8.8.8]",
            "http://[2001:db8::1]:11434",
            "http://0.0.0.0:11434",
            "http://2130706433/v1",
            "http://127.1/v1",
            "http://localhost:0/v1",
            "http://localhost:99999/v1",
            "http://localhost:/v1",
            "http://local host/v1",
            "http://127.0.0.1\\@example.com",
            "http://%6c%6fcalhost/v1",
            "ftp://127.0.0.1/v1",
            "127.0.0.1:11434/v1",
            "http://",
            "",
        ] {
            assert!(!is_loopback(remote), "{remote}");
        }
    }

    #[test]
    fn an_embedder_is_refused_for_a_remote_address_or_without_a_model() {
        assert!(Embedder::local("https://api.openai.com/v1", DEFAULT_MODEL).is_none());
        assert!(Embedder::local(DEFAULT_BASE_URL, "  ").is_none());
        let embedder = Embedder::local("http://localhost:11434/v1/", " nomic-embed-text ")
            .expect("local address");
        assert_eq!(embedder.base_url(), "http://localhost:11434/v1");
        assert_eq!(embedder.model(), "nomic-embed-text");
    }

    #[test]
    fn the_exchange_posts_the_texts_and_reads_the_vectors_in_order() {
        let reply = r#"{"object":"list","model":"nomic-embed-text","data":[
            {"object":"embedding","index":1,"embedding":[0.0,1.0,0.5]},
            {"object":"embedding","index":0,"embedding":[1.0,0.0,-0.5]}
        ],"usage":{"prompt_tokens":4,"total_tokens":4}}"#;
        let server = Server::start(vec![Reply::status(200, reply)]);
        let vectors = embedder(&server, "nomic-embed-text")
            .embed(
                &["first passage".to_string(), "second".to_string()],
                Purpose::Document,
                &Cancel::new(),
            )
            .unwrap();
        assert_eq!(vectors, vec![vec![1.0, 0.0, -0.5], vec![0.0, 1.0, 0.5]]);
        let requests = server.requests();
        let (head, body) = &requests[0];
        assert!(head.starts_with("POST /v1/embeddings "), "{head}");
        let lower = head.to_ascii_lowercase();
        assert!(lower.contains("content-type: application/json"), "{head}");
        assert!(lower.contains("accept: application/json"), "{head}");
        assert!(!lower.contains("authorization"), "{head}");
        let sent: Value = serde_json::from_str(body).unwrap();
        assert_eq!(sent["model"], "nomic-embed-text");
        assert_eq!(
            sent["input"],
            json!(["search_document: first passage", "search_document: second"])
        );
    }

    #[test]
    fn a_query_gets_its_own_prefix_and_other_models_get_none() {
        let reply = r#"{"data":[{"index":0,"embedding":[0.5,0.5]}]}"#;
        let server = Server::start(vec![Reply::status(200, reply), Reply::status(200, reply)]);
        let texts = ["where is the key".to_string()];
        embedder(&server, "nomic-embed-text:v1.5")
            .embed(&texts, Purpose::Query, &Cancel::new())
            .unwrap();
        embedder(&server, "mxbai-embed-large")
            .embed(&texts, Purpose::Query, &Cancel::new())
            .unwrap();
        let inputs: Vec<Value> = server
            .requests()
            .iter()
            .map(|(_, body)| serde_json::from_str::<Value>(body).unwrap()["input"].clone())
            .collect();
        assert_eq!(inputs[0], json!(["search_query: where is the key"]));
        assert_eq!(inputs[1], json!(["where is the key"]));
    }

    #[test]
    fn an_unknown_model_is_reported_with_the_message_of_the_server() {
        let body = r#"{"error":{"message":"model \"nomic-embed-text\" not found, try pulling it first","type":"api_error"}}"#;
        let server = Server::start(vec![Reply::status(404, body)]);
        let error = embedder(&server, DEFAULT_MODEL)
            .embed(&["a".to_string()], Purpose::Document, &Cancel::new())
            .unwrap_err();
        match error {
            Error::BadRequest { status, message } => {
                assert_eq!(status, 404);
                assert!(message.contains("not found"), "{message}");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_closed_port_is_a_network_failure() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let embedder = Embedder::local(&format!("http://{address}/v1"), DEFAULT_MODEL).unwrap();
        let error = embedder
            .embed(&["a".to_string()], Purpose::Document, &Cancel::new())
            .unwrap_err();
        assert!(matches!(error, Error::Network(_)), "{error:?}");
    }

    #[test]
    fn a_redirect_is_not_followed() {
        let elsewhere = Server::start(vec![Reply::status(200, r#"{"data":[]}"#)]);
        let server = Server::start(vec![
            Reply::status(307, "").header("Location", &format!("{}/v1/embeddings", elsewhere.url)),
        ]);
        let error = embedder(&server, DEFAULT_MODEL)
            .embed(
                &["secret note".to_string()],
                Purpose::Document,
                &Cancel::new(),
            )
            .unwrap_err();
        assert!(
            matches!(error, Error::BadRequest { status: 307, .. }),
            "{error:?}"
        );
        assert!(elsewhere.requests().is_empty());
    }

    #[test]
    fn the_transport_refuses_a_remote_address_even_when_asked_directly() {
        let config = Config::new(ApiKey::new(""));
        let refused = transport::start_local(
            &config,
            "http://example.com/v1/embeddings",
            "{}".into(),
            &Cancel::new(),
        );
        assert!(matches!(refused, Err(Error::Network(_))));
    }

    #[test]
    fn answers_that_do_not_fit_the_request_are_unreadable() {
        for (body, expected) in [
            ("not json", 1),
            (r#"{"vectors":[]}"#, 1),
            (r#"{"data":[{"index":0,"embedding":[1.0]}]}"#, 2),
            (
                r#"{"data":[{"index":0,"embedding":[1.0]},{"index":1,"embedding":[1.0,2.0]}]}"#,
                2,
            ),
            (r#"{"data":[{"index":0,"embedding":[]}]}"#, 1),
            (r#"{"data":[{"index":0,"embedding":["x"]}]}"#, 1),
            (
                r#"{"data":[{"index":0,"embedding":[1.0]},{"index":0,"embedding":[2.0]}]}"#,
                2,
            ),
        ] {
            assert!(
                matches!(parse(body, expected), Err(Error::Protocol(_))),
                "{body}"
            );
        }
        assert_eq!(
            parse(r#"{"data":[{"embedding":[1.0]},{"embedding":[2.0]}]}"#, 2).unwrap(),
            vec![vec![1.0], vec![2.0]]
        );
    }
}
