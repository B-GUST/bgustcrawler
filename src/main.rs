use bgustcrawler::{start_background_consumer, scheduler::SchedulerManager};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    println!("👾 [CRAWLER] Starting bgustcrawler Daemon...");

    // 1. Initialize and start the Scheduled Tasks Manager
    let sched_manager = SchedulerManager::new().await?;
    let scheduler_handle = tokio::spawn(async move {
        if let Err(e) = sched_manager.start().await {
            eprintln!("⚠️ [CRAWLER] Scheduler error: {:?}", e);
        }
    });

    // 2. Initialize and start the Redpanda Background Task Consumer
    let brokers = std::env::var("REDPANDA_ENDPOINT")
        .unwrap_or_else(|_| "localhost:9094".to_string());
    let consumer_handle = tokio::spawn(async move {
        if let Err(e) = start_background_consumer(&brokers).await {
            eprintln!("⚠️ [CRAWLER] Consumer error: {:?}", e);
        }
    });

    println!("👾 [CRAWLER] Daemon components initialized. Running...");
    let _ = tokio::join!(scheduler_handle, consumer_handle);

    Ok(())
}
