mod consumer;
mod storage;
mod producer;
pub mod scheduler;

use anyhow::Result;
use bgustscraper::worker::{PlaywrightWorker, ScrapingEngine, ScrapeOptions};
use crate::storage::StorageManager;
use crate::producer::Producer;
use sha2::{Sha256, Digest};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use serde_json::json;
use url::Url;
use uuid::Uuid;

/// Default TTL for the URL deduplication cache (1 hour), overridable via
/// the `CRAWLER_DEDUP_TTL_SECS` environment variable.
const DEDUP_DEFAULT_TTL_SECS: u64 = 3600;
/// Upper bound on cached URLs, keeping memory usage predictable.
const DEDUP_MAX_ENTRIES: usize = 100_000;

/// Thread-safe URL deduplication cache with per-entry TTL.
///
/// Unlike a permanent Bloom filter, entries expire after `ttl` so recurring
/// jobs (e.g. `tasas_bcv`) can be crawled again once the window has elapsed.
struct DedupCache {
    seen: Mutex<HashMap<String, Instant>>,
    ttl: Duration,
    max_entries: usize,
}

impl DedupCache {
    fn new(ttl: Duration, max_entries: usize) -> Self {
        Self {
            seen: Mutex::new(HashMap::new()),
            ttl,
            max_entries,
        }
    }

    /// Returns `true` when `key` is already cached within the TTL window
    /// (measured against the injectable `now`). Expired entries are purged
    /// and fresh sightings are recorded against `now`.
    fn is_duplicate_at(&self, key: &str, now: Instant) -> bool {
        let mut seen = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        let ttl = self.ttl;
        seen.retain(|_, seen_at| now.saturating_duration_since(*seen_at) < ttl);
        if let Some(seen_at) = seen.get(key) {
            if now.saturating_duration_since(*seen_at) < ttl {
                return true;
            }
        }
        if seen.len() >= self.max_entries {
            // Evict the oldest entry to keep the cache bounded.
            let oldest = seen
                .iter()
                .min_by_key(|(_, seen_at)| **seen_at)
                .map(|(k, _)| k.clone());
            if let Some(oldest) = oldest {
                seen.remove(&oldest);
            }
        }
        seen.insert(key.to_string(), now);
        false
    }

    /// Convenience wrapper using the current instant.
    fn is_duplicate(&self, key: &str) -> bool {
        self.is_duplicate_at(key, Instant::now())
    }
}

fn dedup_cache() -> &'static DedupCache {
    static CACHE: OnceLock<DedupCache> = OnceLock::new();
    CACHE.get_or_init(|| {
        let ttl_secs = std::env::var("CRAWLER_DEDUP_TTL_SECS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(DEDUP_DEFAULT_TTL_SECS);
        DedupCache::new(Duration::from_secs(ttl_secs), DEDUP_MAX_ENTRIES)
    })
}

/// Anti-SSRF allowlist: only public `http`/`https` URLs are crawlable.
///
/// Blocks non-HTTP schemes (`file://`, ...), internal hostnames
/// (`localhost`, `*.local`, `*.internal`) and IPv4 loopback/private/
/// link-local/unspecified addresses as well as IPv6 loopback/ULA/link-local/
/// unspecified and IPv4-mapped forms.
pub fn validate_public_url(raw: &str) -> Result<Url> {
    let parsed = Url::parse(raw).map_err(|e| anyhow::anyhow!("invalid URL '{}': {}", raw, e))?;
    match parsed.scheme() {
        "http" | "https" => {}
        other => return Err(anyhow::anyhow!("blocked non-HTTP scheme '{}' in URL '{}'", other, raw)),
    }
    match parsed.host() {
        None => return Err(anyhow::anyhow!("URL '{}' has no host", raw)),
        Some(url::Host::Domain(domain)) => {
            let host = domain.trim_end_matches('.').to_ascii_lowercase();
            if host == "localhost"
                || host.ends_with(".localhost")
                || host.ends_with(".local")
                || host.ends_with(".internal")
            {
                return Err(anyhow::anyhow!("blocked internal host '{}' in URL '{}'", host, raw));
            }
        }
        Some(url::Host::Ipv4(v4)) => {
            if is_blocked_ipv4(v4) {
                return Err(anyhow::anyhow!("blocked private IP '{}' in URL '{}'", v4, raw));
            }
        }
        Some(url::Host::Ipv6(v6)) => {
            if is_blocked_ipv6(v6) {
                return Err(anyhow::anyhow!("blocked private IP '[{}]' in URL '{}'", v6, raw));
            }
        }
    }
    Ok(parsed)
}

fn is_blocked_ipv4(ip: std::net::Ipv4Addr) -> bool {
    // Loopback (127.0.0.0/8), private (10/8, 172.16/12, 192.168/16),
    // link-local (169.254.0.0/16) and unspecified (0.0.0.0).
    ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified()
}

fn is_blocked_ipv6(ip: std::net::Ipv6Addr) -> bool {
    if ip.is_loopback() || ip.is_unspecified() {
        return true;
    }
    let head = ip.segments()[0];
    let unique_local = (head & 0xfe00) == 0xfc00; // fc00::/7
    let link_local = (head & 0xffc0) == 0xfe80; // fe80::/10
    if unique_local || link_local {
        return true;
    }
    // IPv4-mapped forms inherit the IPv4 rules.
    ip.to_ipv4_mapped().map(is_blocked_ipv4).unwrap_or(false)
}

/// RAII guard that closes the Playwright/Chromium worker on every exit
/// path (success, error and early return), preventing Chromium leaks.
struct WorkerGuard(PlaywrightWorker);

impl WorkerGuard {
    fn new(worker: PlaywrightWorker) -> Self {
        Self(worker)
    }
}

impl Drop for WorkerGuard {
    fn drop(&mut self) {
        let _ = self.0.exit();
    }
}

pub async fn run_crawler(
    url: &str,
    deep_scan: bool,
    client_id: Option<&str>,
    project_id: Option<&str>,
    domain: Option<&str>,
) -> Result<String> {
    // 1. Anti-SSRF: refuse non-public targets before touching the browser.
    validate_public_url(url)?;

    // 2. TTL-based deduplication
    if dedup_cache().is_duplicate(url) {
        eprintln!("🚫 [CRAWLER] URL already visited (deduplicated by TTL cache): {}", url);
        return Ok("DUPLICATE_SKIPPED".to_string());
    }

    eprintln!("🚀 [CRAWLER] Crawling URL: {}", url);
    let mut worker = WorkerGuard::new(PlaywrightWorker::new(true, ScrapingEngine::Playwright)?);
    let storage = StorageManager::new().await?;

    let response = worker.0.scrape(url, Some(ScrapeOptions {
        deep_scan,
        semantic_embeddings: None,
        text: None,
        prompt: None,
    }))?;

    if response.status == "success" {
        let markdown = response.markdown.unwrap_or_else(|| "No markdown available".to_string());
        let id = Uuid::new_v4().to_string();

        // 3. Data Lineage: Compute SHA-256 hash of original text
        let mut hasher = Sha256::new();
        hasher.update(markdown.as_bytes());
        let sha256_bytes = hasher.finalize();
        let sha256_hash = sha256_bytes.iter().map(|b| format!("{:02x}", b)).collect::<String>();

        // 4. Save raw file to Object Storage (MinIO/S3) and SurrealDB metadata
        let pointer = storage.save_object(&id, markdown.as_bytes().to_vec(), "text/markdown").await?;
        eprintln!("📥 [CRAWLER] Saved document to object store at {}", pointer);

        // 5. Publish message to Redpanda/Kafka under "crawl_results"
        let redpanda_endpoint = std::env::var("REDPANDA_ENDPOINT")
            .unwrap_or_else(|_| "localhost:9094".to_string());
        match Producer::new(&redpanda_endpoint) {
            Ok(producer) => {
                let payload = json!({
                    "id": id,
                    "client_id": client_id.unwrap_or("client_default"),
                    "project_id": project_id.unwrap_or("project_default"),
                    "domain": domain.unwrap_or("general"),
                    "url": url,
                    "pointer": pointer,
                    "sha256": sha256_hash,
                    "content": markdown
                });

                match producer.send_message("crawl_results", &id, &payload.to_string()).await {
                    Ok(_) => eprintln!("📢 [CRAWLER] Published crawl results to Redpanda for URL: {}", url),
                    Err(e) => eprintln!("⚠️ [CRAWLER] Failed to publish message to Redpanda: {:?}", e),
                }
            }
            Err(e) => {
                eprintln!("⚠️ [CRAWLER] Failed to initialize Kafka producer: {:?}", e);
            }
        }

        Ok(pointer)
    } else {
        Err(anyhow::anyhow!("Crawler failed: {}", response.message.unwrap_or_default()))
    }
}

pub async fn start_background_consumer(brokers: &str) -> Result<()> {
    let consumer = consumer::Consumer::new(brokers, "crawler_group", &["crawl_tasks"])?;
    consumer.listen(|payload| async move {
        eprintln!("Received background task: {}", payload);
        if let Ok(req) = serde_json::from_str::<serde_json::Value>(&payload) {
            if let Some(url) = req["url"].as_str() {
                let client_id = req["client_id"].as_str();
                let project_id = req["project_id"].as_str();
                let domain = req["domain"].as_str();
                let deep_scan = req["deep_scan"].as_bool().unwrap_or(false);
                let _ = run_crawler(url, deep_scan, client_id, project_id, domain).await;
            }
        }
    }).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn validate_public_url_accepts_public_https() {
        assert!(validate_public_url("https://www.bcv.org.ve/").is_ok());
    }

    #[test]
    fn validate_public_url_rejects_loopback_and_metadata_targets() {
        assert!(validate_public_url("http://127.0.0.1").is_err());
        assert!(validate_public_url("http://169.254.169.254/latest/meta-data/").is_err());
        assert!(validate_public_url("http://10.0.0.1").is_err());
        assert!(validate_public_url("http://localhost").is_err());
        assert!(validate_public_url("file:///etc/passwd").is_err());
    }

    #[test]
    fn validate_public_url_rejects_internal_names_and_mapped_ips() {
        assert!(validate_public_url("http://intranet.local/").is_err());
        assert!(validate_public_url("http://db.internal/").is_err());
        assert!(validate_public_url("http://[::1]/").is_err());
        assert!(validate_public_url("http://[::ffff:127.0.0.1]/").is_err());
    }

    #[test]
    fn dedup_cache_expires_entries_after_ttl() {
        let cache = DedupCache::new(Duration::from_secs(1), DEDUP_MAX_ENTRIES);
        let t0 = Instant::now();
        assert!(
            !cache.is_duplicate_at("https://www.bcv.org.ve/", t0),
            "first sighting must not be a duplicate"
        );
        assert!(
            cache.is_duplicate_at("https://www.bcv.org.ve/", t0 + Duration::from_millis(500)),
            "within the TTL the URL must be deduplicated"
        );
        assert!(
            !cache.is_duplicate_at("https://www.bcv.org.ve/", t0 + Duration::from_millis(1500)),
            "after the TTL the URL must be crawlable again"
        );
    }

    #[test]
    fn dedup_cache_zero_ttl_never_deduplicates() {
        let cache = DedupCache::new(Duration::from_millis(0), DEDUP_MAX_ENTRIES);
        let t0 = Instant::now();
        assert!(!cache.is_duplicate_at("https://example.com/", t0));
        assert!(!cache.is_duplicate_at("https://example.com/", t0 + Duration::from_millis(1)));
    }
}
