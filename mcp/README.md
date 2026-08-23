# bgustcrawler-mcp 🤖

**MCP server (Model Context Protocol) para `bgustcrawler`** — expone el pipeline de ingesta distribuida, deduplicación y programación como tools MCP vía stdio.

Instalación: `cargo install bgustcrawler-mcp`

## Tools

| Tool | Descripción |
|---|---|
| `crawl_url` | Crawlea una URL por el pipeline de ingesta: dedup Bloom → scrape → objeto store (MinIO/S3) → Redpanda. |
| `list_seed_jobs` | Devuelve el job por defecto (`tasas_bcv`) que se siembra en SurrealDB. |
| `health` | Estado del runtime: worker Node, modelos y stack de ingesta. |

## Requisitos de runtime

- `worker/` (worker Node.js de Playwright) y dependencias npm instaladas.
- Stack de ingesta: Redpanda (`localhost:9094`), SurrealDB (`localhost:8000`) y MinIO/S3.
- Para `analyze_legal` (heredado de bgustscraper): `bash scripts/download_models.sh`.

## Configuración en el cliente MCP

```json
{
  "mcpServers": {
    "bgustcrawler": {
      "command": "bgustcrawler-mcp"
    }
  }
}
```