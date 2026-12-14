use aws_sdk_s3 as s3;
use anyhow::{anyhow, Result};
use surrealdb::engine::remote::http::Client;
use surrealdb::Surreal;
use serde::{Serialize, Deserialize};

/// Shared SurrealDB configuration, read from the environment:
/// `SURREALDB_ENDPOINT` (default `"127.0.0.1:8001"`),
/// `SURREALDB_USER` / `SURREALDB_PASS` (fail-closed, required),
/// `SURREALDB_NAMESPACE` (default `"bgust"`) and
/// `SURREALDB_DATABASE` (default `"ecosystem"`).
/// Returns `(endpoint, user, password, namespace, database)`.
pub(crate) fn surreal_config() -> Result<(String, String, String, String, String)> {
    let endpoint = env_or("SURREALDB_ENDPOINT", "127.0.0.1:8001");
    let user = required_env("SURREALDB_USER")?;
    let password = required_env("SURREALDB_PASS")?;
    let namespace = env_or("SURREALDB_NAMESPACE", "bgust");
    let database = env_or("SURREALDB_DATABASE", "ecosystem");
    Ok((endpoint, user, password, namespace, database))
}

/// Fail-closed lookup: credentials must be present and non-empty.
fn required_env(key: &str) -> Result<String> {
    match std::env::var(key) {
        Ok(v) if !v.trim().is_empty() => Ok(v),
        _ => Err(anyhow!("{} is required and must not be empty", key)),
    }
}

/// Environment lookup falling back to `default` when unset or empty.
pub(crate) fn env_or(key: &str, default: &str) -> String {
    match std::env::var(key) {
        Ok(v) if !v.trim().is_empty() => v,
        _ => default.to_string(),
    }
}

pub struct StorageManager {
    s3_client: s3::Client,
    db: Surreal<Client>,
    bucket: String,
}

#[derive(Serialize, Deserialize)]
struct DataPointer {
    id: String,
    bucket: String,
    key: String,
    mime_type: String,
}

impl StorageManager {
    pub async fn new() -> Result<Self> {
        let (endpoint, user, password, namespace, database) = surreal_config()?;

        let minio_endpoint = env_or("MINIO_ENDPOINT", "http://localhost:9000");
        let bucket = env_or("MINIO_BUCKET", "bgust-data");

        let shared_config = aws_config::defaults(aws_config::BehaviorVersion::latest())
            .endpoint_url(minio_endpoint)
            .load().await;
        let s3_config = s3::config::Builder::from(&shared_config).force_path_style(true).build();
        let s3_client = s3::Client::from_conf(s3_config);

        let db = Surreal::new::<surrealdb::engine::remote::http::Http>(endpoint.as_str()).await?;
        db.signin(surrealdb::opt::auth::Root {
            username: user,
            password,
        }).await?;
        db.use_ns(namespace).use_db(database).await?;

        Ok(Self { s3_client, db, bucket })
    }

    pub async fn save_object(&self, id: &str, data: Vec<u8>, mime: &str) -> Result<String> {
        let key = format!("raw/{}", id);

        self.s3_client.put_object()
            .bucket(&self.bucket)
            .key(&key)
            .body(data.into())
            .send().await?;

        let pointer = DataPointer {
            id: id.to_string(),
            bucket: self.bucket.clone(),
            key: key.clone(),
            mime_type: mime.to_string(),
        };

        let _: Option<serde_json::Value> = self.db.create(("pointers", id))
            .content(serde_json::to_value(&pointer)?)
            .await?;

        Ok(format!("s3://{}/{}", self.bucket, key))
    }
}
