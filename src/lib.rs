mod consumer;
mod storage;
pub mod search;
pub mod legal;

use anyhow::Result;
use bgustscraper::worker::{PlaywrightWorker, ScrapingEngine, ScrapeOptions};
use crate::storage::StorageManager;
use uuid::Uuid;

pub async fn run_crawler(url: &str, deep_scan: bool) -> Result<String> {
    let mut worker = PlaywrightWorker::new(true, ScrapingEngine::Playwright)?;
    let storage = StorageManager::new().await?;

    let response = worker.scrape(url, Some(ScrapeOptions {
        deep_scan,
        semantic_embeddings: None,
        text: None,
        prompt: None,
    }))?;
    
    if response.status == "success" {
        let markdown = response.markdown.unwrap_or_else(|| "No markdown available".to_string());
        let id = Uuid::new_v4().to_string();
        
        let pointer = storage.save_object(&id, markdown.as_bytes().to_vec(), "text/markdown").await?;
        Ok(pointer)
    } else {
        Err(anyhow::anyhow!("Crawler failed: {}", response.message.unwrap_or_default()))
    }
}

pub async fn start_background_consumer(brokers: &str) -> Result<()> {
    let consumer = consumer::Consumer::new(brokers, "crawler_group", &["crawl_tasks"]);
    consumer.listen(|payload| async move {
        println!("Received background task: {}", payload);
        if let Ok(req) = serde_json::from_str::<serde_json::Value>(&payload) {
            if let Some(url) = req["url"].as_str() {
                let _ = run_crawler(url, false).await;
            }
        }
    }).await
}
