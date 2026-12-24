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

## Licencia

`bgustcrawler-mcp` se distribuye bajo la **Business Source License 1.1 (BSL-1.1)**
(texto completo en [`LICENSE`](./LICENSE), copia byte-idéntica a la del crate raíz).

*   **Licensor:** Benito August (B-GUST Ecosystem, https://bgustops.com)
*   **Change Date:** 2030-07-12 — a partir de esa fecha la obra pasa a la **Apache License, Version 2.0**
*   **Use Limit:** el uso comercial está permitido solo si la organización usuaria tiene 5 empleados o menos y genera menos de USD 100.000 en ingresos brutos anuales, y no ofrece el Software como servicio gestionado o SaaS a terceros.

El uso productivo por encima de ese Límite de Uso requiere una licencia comercial:
consulta [`COMMERCIAL_LICENSE.md`](../COMMERCIAL_LICENSE.md) o escribe a
<services@bgustops.com>. Los avisos de terceros están en [`NOTICE`](../NOTICE) y
[`CREDITS.md`](../CREDITS.md).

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