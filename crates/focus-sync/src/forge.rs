use std::time::Duration;

use serde_json::Value;

const CONNECT_WITHIN: Duration = Duration::from_secs(10);
const ANSWER_WITHIN: Duration = Duration::from_secs(20);
const BODY_LIMIT: u64 = 1024 * 1024;
const GITHUB_API: &str = "https://api.github.com";
const GITHUB_WEB: &str = "https://github.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Forge {
    GitHub,
    Forgejo,
    Gitea,
    Other,
}

impl Forge {
    pub const ALL: [Forge; 4] = [Forge::GitHub, Forge::Forgejo, Forge::Gitea, Forge::Other];

    pub fn id(self) -> &'static str {
        match self {
            Forge::GitHub => "github",
            Forge::Forgejo => "forgejo",
            Forge::Gitea => "gitea",
            Forge::Other => "other",
        }
    }

    pub fn from_id(id: &str) -> Option<Forge> {
        Forge::ALL.into_iter().find(|f| f.id() == id)
    }

    pub fn has_api(self) -> bool {
        self != Forge::Other
    }

    pub fn needs_server(self) -> bool {
        matches!(self, Forge::Forgejo | Forge::Gitea)
    }

    fn web(self, server: &str) -> Option<String> {
        match self {
            Forge::GitHub => Some(GITHUB_WEB.to_string()),
            Forge::Forgejo | Forge::Gitea => server_address(server),
            Forge::Other => None,
        }
    }

    fn api(self, server: &str) -> Option<String> {
        match self {
            Forge::GitHub => Some(GITHUB_API.to_string()),
            Forge::Forgejo | Forge::Gitea => server_address(server).map(|s| format!("{s}/api/v1")),
            Forge::Other => None,
        }
    }

    pub fn clone_url(self, server: &str, repository: &str) -> Option<String> {
        if self == Forge::Other {
            let url = repository.trim();
            return (!url.is_empty() && !url.contains(char::is_whitespace))
                .then(|| url.to_string());
        }
        let (owner, name) = repository_parts(repository)?;
        Some(format!("{}/{owner}/{name}.git", self.web(server)?))
    }

    pub fn repository_page(self, server: &str, repository: &str) -> Option<String> {
        let (owner, name) = repository_parts(repository)?;
        Some(format!("{}/{owner}/{name}", self.web(server)?))
    }

    pub fn token_page(self, server: &str) -> Option<String> {
        match self {
            Forge::GitHub => Some(format!("{GITHUB_WEB}/settings/personal-access-tokens/new")),
            Forge::Forgejo | Forge::Gitea => {
                server_address(server).map(|s| format!("{s}/user/settings/applications"))
            }
            Forge::Other => None,
        }
    }

    pub fn git_user(self, login: Option<&str>) -> String {
        match (self, login) {
            (Forge::GitHub, _) => "x-access-token".to_string(),
            (_, Some(login)) if !login.is_empty() => login.to_string(),
            _ => "oauth2".to_string(),
        }
    }

    fn headers(self, token: &str) -> Vec<(&'static str, String)> {
        match self {
            Forge::GitHub => vec![
                ("Authorization", format!("Bearer {}", token.trim())),
                ("Accept", "application/vnd.github+json".to_string()),
                ("X-GitHub-Api-Version", "2022-11-28".to_string()),
            ],
            _ => vec![
                ("Authorization", format!("token {}", token.trim())),
                ("Accept", "application/json".to_string()),
            ],
        }
    }
}

pub fn server_address(text: &str) -> Option<String> {
    let text = text.trim().trim_end_matches('/');
    let (scheme, rest) = text
        .split_once("://")
        .filter(|(scheme, _)| matches!(*scheme, "https" | "http"))?;
    let host = rest.split('/').next().unwrap_or_default();
    if host.is_empty()
        || host.contains('@')
        || rest.contains(char::is_whitespace)
        || rest.contains(['?', '#'])
        || (scheme == "http" && !is_loopback(host))
    {
        return None;
    }
    Some(format!("{scheme}://{rest}"))
}

fn is_loopback(host: &str) -> bool {
    let name = match host.strip_prefix('[') {
        Some(rest) => rest.split(']').next().unwrap_or_default(),
        None => host.rsplit_once(':').map_or(host, |(name, _)| name),
    };
    name == "localhost"
        || name
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

pub fn repository_parts(text: &str) -> Option<(String, String)> {
    let text = text.trim().trim_end_matches('/');
    let text = text.strip_suffix(".git").unwrap_or(text);
    let mut parts = text.rsplit('/');
    let name = parts.next()?.trim();
    let owner = parts.next()?.trim();
    let valid = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (valid(owner) && valid(name)).then(|| (owner.to_string(), name.to_string()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    pub forge: Option<Forge>,
    pub server: String,
    pub repository: String,
}

pub fn detect(url: &str) -> Option<Detected> {
    let url = url.trim();
    let (host, path) = if let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
    {
        let (host, path) = rest.split_once('/')?;
        (host.rsplit('@').next()?.to_string(), path.to_string())
    } else if let Some(rest) = url.strip_prefix("ssh://") {
        let (host, path) = rest.split_once('/')?;
        let host = host.rsplit('@').next()?;
        (host.split(':').next()?.to_string(), path.to_string())
    } else {
        let (user_host, path) = url.split_once(':')?;
        if user_host.contains('/') {
            return None;
        }
        (user_host.rsplit('@').next()?.to_string(), path.to_string())
    };
    let (owner, name) = repository_parts(&path)?;
    let repository = format!("{owner}/{name}");
    let bare_host = host.split(':').next().unwrap_or_default();
    if bare_host.eq_ignore_ascii_case("github.com") {
        return Some(Detected {
            forge: Some(Forge::GitHub),
            server: String::new(),
            repository,
        });
    }
    let server = if url.starts_with("http://") || url.starts_with("https://") {
        let scheme = if url.starts_with("http://") {
            "http"
        } else {
            "https"
        };
        let prefix = path
            .trim_end_matches('/')
            .strip_suffix(&format!("{owner}/{name}.git"))
            .or_else(|| {
                path.trim_end_matches('/')
                    .strip_suffix(&format!("{owner}/{name}"))
            })
            .unwrap_or_default()
            .trim_end_matches('/');
        if prefix.is_empty() {
            format!("{scheme}://{host}")
        } else {
            format!("{scheme}://{host}/{prefix}")
        }
    } else {
        format!("https://{bare_host}")
    };
    let forge = if bare_host.eq_ignore_ascii_case("codeberg.org") {
        Some(Forge::Forgejo)
    } else if bare_host.eq_ignore_ascii_case("gitea.com") {
        Some(Forge::Gitea)
    } else {
        None
    };
    Some(Detected {
        forge,
        server,
        repository,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoInfo {
    pub full_name: String,
    pub private: bool,
    pub default_branch: Option<String>,
    pub empty: Option<bool>,
    pub can_push: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub login: Option<String>,
    pub repository: Option<RepoInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApiError {
    #[error("the token was refused")]
    Unauthorized,
    #[error("refused: {0}")]
    Forbidden(String),
    #[error("answer {status}: {message}")]
    Refused { status: u16, message: String },
    #[error("{0}")]
    Network(String),
    #[error("the address of the server is not valid")]
    BadServer,
    #[error("the repository is not written owner/name")]
    BadRepository,
}

struct Api {
    forge: Forge,
    base: String,
    token: String,
    agent: ureq::Agent,
}

struct Answer {
    status: u16,
    body: Value,
}

impl Api {
    fn new(forge: Forge, server: &str, token: &str) -> Result<Api, ApiError> {
        let base = forge.api(server).ok_or(ApiError::BadServer)?;
        let loopback = base.starts_with("http://");
        let mut config = ureq::Agent::config_builder()
            .tls_config(tls())
            .user_agent("focus")
            .https_only(!loopback)
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_connect(Some(CONNECT_WITHIN))
            .timeout_recv_response(Some(ANSWER_WITHIN))
            .timeout_per_read(Some(ANSWER_WITHIN));
        if loopback {
            config = config.proxy(None);
        }
        Ok(Api {
            forge,
            base,
            token: token.to_string(),
            agent: config.build().into(),
        })
    }

    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Answer, ApiError> {
        let url = format!("{}{path}", self.base);
        let headers = self.forge.headers(&self.token);
        let result = match (method, body) {
            ("POST", Some(body)) => {
                let mut request = self.agent.post(&url);
                for (name, value) in &headers {
                    request = request.header(*name, value.as_str());
                }
                request
                    .header("Content-Type", "application/json")
                    .send(body.to_string())
            }
            _ => {
                let mut request = self.agent.get(&url);
                for (name, value) in &headers {
                    request = request.header(*name, value.as_str());
                }
                request.call()
            }
        };
        let mut response = result.map_err(|error| ApiError::Network(error.to_string()))?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .with_config()
            .limit(BODY_LIMIT)
            .read_to_string()
            .unwrap_or_default();
        let body = serde_json::from_str(&text).unwrap_or(Value::Null);
        Ok(Answer { status, body })
    }
}

fn message(answer: &Answer) -> String {
    answer
        .body
        .get("message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("HTTP {}", answer.status))
}

fn repo_info(body: &Value) -> RepoInfo {
    RepoInfo {
        full_name: body
            .get("full_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        private: body
            .get("private")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        default_branch: body
            .get("default_branch")
            .and_then(Value::as_str)
            .filter(|b| !b.is_empty())
            .map(str::to_string),
        empty: body.get("empty").and_then(Value::as_bool),
        can_push: body
            .get("permissions")
            .and_then(|p| p.get("push"))
            .and_then(Value::as_bool),
    }
}

fn refused(answer: &Answer) -> ApiError {
    match answer.status {
        401 => ApiError::Unauthorized,
        403 => ApiError::Forbidden(message(answer)),
        status => ApiError::Refused {
            status,
            message: message(answer),
        },
    }
}

pub fn check(forge: Forge, server: &str, repository: &str, token: &str) -> Result<Check, ApiError> {
    let (owner, name) = repository_parts(repository).ok_or(ApiError::BadRepository)?;
    let api = Api::new(forge, server, token)?;
    let user = api.call("GET", "/user", None)?;
    let login = match user.status {
        200 => user
            .body
            .get("login")
            .and_then(Value::as_str)
            .map(str::to_string),
        401 => return Err(ApiError::Unauthorized),
        _ => None,
    };
    let repo = api.call("GET", &format!("/repos/{owner}/{name}"), None)?;
    let repository = match repo.status {
        200 => Some(repo_info(&repo.body)),
        404 => None,
        _ => return Err(refused(&repo)),
    };
    Ok(Check { login, repository })
}

pub fn create(
    forge: Forge,
    server: &str,
    repository: &str,
    token: &str,
    login: Option<&str>,
) -> Result<RepoInfo, ApiError> {
    let (owner, name) = repository_parts(repository).ok_or(ApiError::BadRepository)?;
    let api = Api::new(forge, server, token)?;
    let path = if login.is_none_or(|login| login.eq_ignore_ascii_case(&owner)) {
        "/user/repos".to_string()
    } else {
        format!("/orgs/{owner}/repos")
    };
    let body = serde_json::json!({
        "name": name,
        "private": true,
        "auto_init": false,
    });
    let answer = api.call("POST", &path, Some(&body))?;
    match answer.status {
        200 | 201 => Ok(repo_info(&answer.body)),
        _ => Err(refused(&answer)),
    }
}

fn tls() -> ureq::tls::TlsConfig {
    let builder = ureq::tls::TlsConfig::builder();
    #[cfg(windows)]
    #[expect(
        deprecated,
        reason = "aws-lc-rs does not build for Windows with cargo-xwin and clang, ring does"
    )]
    let builder = builder.unversioned_rustls_crypto_provider(std::sync::Arc::new(
        rustls::crypto::ring::default_provider(),
    ));
    builder.build()
}
