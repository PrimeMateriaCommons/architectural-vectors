//! TinyURL / short-link service layered over configurable free public domains.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
    time::{SystemTime, UNIX_EPOCH},
};

/// Default free public shortener/host domains supported by Prime Server.
pub const DEFAULT_PUBLIC_DOMAINS: &[&str] = &[
    "tinyurl.com",
    "is.gd",
    "v.gd",
    "da.gd",
    "clck.ru",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TinyUrlEntry {
    pub code: String,
    pub target_url: String,
    pub domain: String,
    pub short_url: String,
    pub created_at: u64,
}

#[derive(Clone, Default)]
pub struct TinyUrlStore {
    entries: Arc<RwLock<HashMap<String, TinyUrlEntry>>>,
    public_domains: Arc<Vec<String>>,
}

impl TinyUrlStore {
    pub fn new(public_domains: Vec<String>) -> Self {
        let domains = if public_domains.is_empty() {
            DEFAULT_PUBLIC_DOMAINS.iter().map(|s| (*s).to_string()).collect()
        } else {
            public_domains
        };
        Self {
            entries: Arc::new(RwLock::new(HashMap::new())),
            public_domains: Arc::new(domains),
        }
    }

    pub fn from_env() -> Self {
        let domains = std::env::var("PRIME_TINYURL_PUBLIC_DOMAINS")
            .ok()
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        Self::new(domains)
    }

    pub fn domains(&self) -> &[String] {
        &self.public_domains
    }

    pub fn shorten(
        &self,
        target_url: &str,
        domain: Option<&str>,
        alias: Option<&str>,
    ) -> Result<TinyUrlEntry, &'static str> {
        if !is_valid_http_url(target_url) {
            return Err("target_url must start with http:// or https://");
        }

        let selected_domain = match domain.map(str::trim).filter(|d| !d.is_empty()) {
            Some(d) => {
                if !self.public_domains.iter().any(|allowed| allowed == d) {
                    return Err("domain is not in the configured free public domains list");
                }
                d.to_string()
            }
            None => self.public_domains[0].clone(),
        };

        let code = match alias.map(str::trim).filter(|a| !a.is_empty()) {
            Some(a) => {
                if !a.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                    return Err("alias must be alphanumeric, '-' or '_'");
                }
                a.to_string()
            }
            None => derive_short_code(target_url, &selected_domain),
        };

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let entry = TinyUrlEntry {
            short_url: format!("https://{selected_domain}/{code}"),
            code: code.clone(),
            target_url: target_url.to_string(),
            domain: selected_domain,
            created_at: now,
        };

        let mut guard = self.entries.write().map_err(|_| "store lock poisoned")?;
        guard.insert(code, entry.clone());
        Ok(entry)
    }

    pub fn resolve(&self, code: &str) -> Option<TinyUrlEntry> {
        self.entries.read().ok()?.get(code).cloned()
    }
}

fn is_valid_http_url(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

fn derive_short_code(target_url: &str, domain: &str) -> String {
    const ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut hasher = Sha3_256::new();
    hasher.update(domain.as_bytes());
    hasher.update(b":");
    hasher.update(target_url.as_bytes());
    let digest = hasher.finalize();
    digest[..7]
        .iter()
        .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
        .collect()
}

#[derive(Deserialize)]
pub struct CreateTinyUrlRequest {
    pub url: String,
    pub domain: Option<String>,
    pub alias: Option<String>,
}

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
}

#[derive(Serialize)]
struct DomainsResponse<'a> {
    domains: &'a [String],
}

pub fn router(store: TinyUrlStore) -> Router {
    Router::new()
        .route("/api/tinyurl", post(create_tinyurl))
        .route("/api/tinyurl/domains", get(list_domains))
        .route("/t/{code}", get(redirect_tinyurl))
        .with_state(store)
}

async fn create_tinyurl(
    State(store): State<TinyUrlStore>,
    Json(payload): Json<CreateTinyUrlRequest>,
) -> Response {
    match store.shorten(&payload.url, payload.domain.as_deref(), payload.alias.as_deref()) {
        Ok(entry) => (StatusCode::CREATED, Json(entry)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ErrorBody { error: msg })).into_response(),
    }
}

async fn list_domains(State(store): State<TinyUrlStore>) -> Json<DomainsResponse<'static>>
where
    // Owned vec cloned for response simplicity
{
    let domains: &'static [String] = Box::leak(store.domains().to_vec().into_boxed_slice());
    Json(DomainsResponse { domains })
}

async fn redirect_tinyurl(
    State(store): State<TinyUrlStore>,
    Path(code): Path<String>,
) -> Response {
    match store.resolve(&code) {
        Some(entry) => Redirect::temporary(&entry.target_url).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ErrorBody {
                error: "short code not found",
            }),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shorten_and_resolve_default_domain() {
        let store = TinyUrlStore::new(vec![]);
        let entry = store
            .shorten("https://example.com/av/docs", None, None)
            .expect("valid URL should shorten");
        assert_eq!(entry.domain, "tinyurl.com");
        assert!(entry.short_url.starts_with("https://tinyurl.com/"));
        let resolved = store.resolve(&entry.code).expect("code should resolve");
        assert_eq!(resolved.target_url, "https://example.com/av/docs");
    }

    #[test]
    fn test_rejects_invalid_url_and_unknown_domain() {
        let store = TinyUrlStore::new(vec![]);
        assert!(store.shorten("ftp://example.com", None, None).is_err());
        assert!(store
            .shorten("https://example.com", Some("evil.invalid"), None)
            .is_err());
    }

    #[test]
    fn test_custom_alias_and_public_domain() {
        let store = TinyUrlStore::new(vec![]);
        let entry = store
            .shorten("https://example.com/meme", Some("is.gd"), Some("meme-av"))
            .expect("custom alias should work");
        assert_eq!(entry.short_url, "https://is.gd/meme-av");
    }
}
