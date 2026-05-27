# bgustcrawler 🕷️

**El motor de ingesta robusta del ecosistema BGUST-NLP.**

`bgustcrawler` es un microservicio diseñado para la recolección masiva de documentos y texto, especializado en evadir sistemas anti-bot y procesar contenido legal complejo. Convierte la web en Markdown limpio y PDFs listos para el pipeline de ingeniería de datos.

## 🚀 Características Principales

-   **Arquitectura Multi-Motor:** failover automático entre Playwright Stealth y Cloudscraper.
-   **Evasión Avanzada:** Spoofing de navigator, emulación de hardware y bypass de TLS.
-   **Deep Scan:** Interacción automática con botones dinámicos de descarga.
-   **Markdown Nativo:** Conversión inteligente de HTML a Markdown para minimizar tokens.
-   **Data Pointers:** Integración directa con MinIO y SurrealDB.

## 🐳 Dockerización
Puedes construir la imagen de producción:
```bash
docker build -t bgust/bgustcrawler:latest .
```
