// ==============================================================================
// bgustcrawler-mcp — Model Context Protocol server (stdio) for bgustcrawler
//
// Exposes the bgustcrawler library as MCP tools over newline-delimited
// JSON-RPC 2.0 on stdin/stdout. Requires the bgustcrawler runtime in the
// working directory: worker/ (Node.js worker) and the ingestion stack
// (Redpanda, SurrealDB, MinIO/S3) for crawl_url.
// ==============================================================================

use std::io::{self, BufRead, Write};
use std::path::Path;

use anyhow::Result;
use bgustcrawler::run_crawler;
use bgustcrawler::scheduler::CrawlerJob;
use serde_json::{Value, json};

const SERVER_NAME: &str = "bgustcrawler-mcp";
const SERVER_VERSION: &str = "0.1.0";
const PROTOCOL_VERSION: &str = "2024-11-05";

fn main() -> Result<()> {
    let runtime = tokio::runtime::Runtime::new()?;
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let request: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                emit(
                    &mut stdout,
                    json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32700, "message": format!("Parse error: {}", e) }
                    }),
                )?;
                continue;
            }
        };

        let response = handle_request(&request, &runtime);
        if request.get("id").is_some() {
            emit(&mut stdout, response)?;
        }
    }

    Ok(())
}

fn emit(stdout: &mut io::Stdout, value: Value) -> Result<()> {
    writeln!(stdout, "{}", value)?;
    stdout.flush()?;
    Ok(())
}

fn handle_request(request: &Value, runtime: &tokio::runtime::Runtime) -> Value {
    let id = request.get("id").cloned().unwrap_or(Value::Null);
    let method = request.get("method").and_then(|m| m.as_str()).unwrap_or("");

    match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": SERVER_NAME, "version": SERVER_VERSION }
            }
        }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "tools": list_tools() }
        }),
        "tools/call" => {
            let params = request.get("params").cloned().unwrap_or(Value::Null);
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            call_tool(&name, &args, id, runtime)
        }
        "notifications/initialized" | "notifications/cancelled" => Value::Null,
        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("Method not found: {}", method) }
        }),
    }
}

fn list_tools() -> Vec<Value> {
    vec![
        json!({
            "name": "crawl_url",
            "description": "Crawl a URL through the distributed ingestion pipeline: deduplication (Bloom), scrape, object storage (MinIO/S3) and Redpanda publish. Requires the Node.js worker and the ingestion stack (Redpanda/SurrealDB/MinIO) running.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "url": { "type": "string", "description": "Target URL." },
                    "deep_scan": { "type": "boolean", "description": "Enable deep scan. Default false." },
                    "client_id": { "type": "string", "description": "Multi-tenant client id. Default 'client_default'." },
                    "project_id": { "type": "string", "description": "Multi-tenant project id. Default 'project_default'." },
                    "domain": { "type": "string", "description": "Semantic domain. Default 'general'." }
                },
                "required": ["url"]
            }
        }),
        json!({
            "name": "list_seed_jobs",
            "description": "Return the default crawler job template seeded into SurrealDB (tasas_bcv).",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "health",
            "description": "Report runtime readiness: Node.js worker presence, NLP model presence and service version.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
    ]
}

fn call_tool(name: &str, args: &Value, id: Value, runtime: &tokio::runtime::Runtime) -> Value {
    let result = match name {
        "crawl_url" => crawl_url(args, runtime),
        "list_seed_jobs" => list_seed_jobs(),
        "health" => health(),
        _ => return json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32602, "message": format!("Unknown tool: {}", name) }
        }),
    };

    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    })
}

fn text_result(content: Value) -> Value {
    json!({ "content": [ { "type": "text", "text": content.to_string() } ], "isError": false })
}

fn error_result(message: &str) -> Value {
    json!({ "content": [ { "type": "text", "text": format!("Error: {}", message) } ], "isError": true })
}

fn arg_str(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

fn crawl_url(args: &Value, runtime: &tokio::runtime::Runtime) -> Value {
    let url = match arg_str(args, "url") {
        Some(u) => u,
        None => return error_result("missing required argument \"url\""),
    };
    let deep_scan = args.get("deep_scan").and_then(|v| v.as_bool()).unwrap_or(false);
    let client_id = arg_str(args, "client_id");
    let project_id = arg_str(args, "project_id");
    let domain = arg_str(args, "domain");

    match runtime.block_on(run_crawler(
        &url,
        deep_scan,
        client_id.as_deref(),
        project_id.as_deref(),
        domain.as_deref(),
    )) {
        Ok(pointer) => text_result(json!({ "status": "success", "pointer": pointer })),
        Err(e) => error_result(&e.to_string()),
    }
}

fn list_seed_jobs() -> Value {
    let job = CrawlerJob {
        name: "tasas_bcv".to_string(),
        cron: "0 0 9 * * Mon-Fri *".to_string(),
        url: "https://www.bcv.org.ve/".to_string(),
        deep_scan: false,
        active: true,
        client_id: "client_default".to_string(),
        project_id: "project_default".to_string(),
        domain: "finance".to_string(),
    };
    text_result(json!({ "jobs": [ job ] }))
}

fn health() -> Value {
    let node_worker = Path::new("worker/index.js").exists();
    let models_present = Path::new("models/nlp-core/tokenizer.json").exists();
    let redpanda = std::env::var("REDPANDA_ENDPOINT")
        .unwrap_or_else(|_| "localhost:9094".to_string());
    let surrealdb = std::env::var("SURREALDB_ENDPOINT")
        .unwrap_or_else(|_| "127.0.0.1:8001".to_string());
    text_result(json!({
        "service": SERVER_NAME,
        "version": SERVER_VERSION,
        "node_worker": node_worker,
        "models_present": models_present,
        "ingestion_stack": { "redpanda": redpanda, "surrealdb": surrealdb, "object_store": "MinIO/S3" }
    }))
}