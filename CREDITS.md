# Créditos y Atribuciones de Código Abierto 📜

Este proyecto es posible gracias a la increíble comunidad global de código abierto. A continuación se detallan de forma exhaustiva todas las bibliotecas, herramientas y modelos utilizados en `bgustcrawler` bajo sus respectivas licencias y atribuciones para garantizar el pleno cumplimiento legal y evitar cualquier infracción de propiedad intelectual.

---

## 🦀 Ecosistema Rust (Núcleo de Rastreo y Orquestación)

El motor principal, la integración con colas distribuidas y la orquestación asíncrona están desarrollados sobre crates de Rust licenciados bajo esquemas permisivos y de código abierto:

*   **[Tokio](https://tokio.rs/) (Licencia MIT):** Runtime asíncrono multi-hilo de alto rendimiento para la orquestación concurrente de tareas y daemon del programador.
*   **[tokio-cron-scheduler](https://github.com/hts/tokio-cron-scheduler) (Licencia MIT):** Programador de tareas tipo cron para ejecuciones periódicas asíncronas en Rust.
*   **[rdkafka](https://github.com/fede1024/rust-rdkafka) (Licencia MIT / BSD-2-Clause):** Bindings de Rust para **librdkafka**, cliente oficial de Apache Kafka/Redpanda de alto rendimiento para colas de mensajería distribuidas.
*   **[surrealdb](https://surrealdb.com/) (Licencia Apache-2.0 / BSL):** Controlador cliente oficial de SurrealDB para la gestión y persistencia distribuida de tareas y URLs.
*   **[aws-sdk-s3](https://github.com/awslabs/aws-sdk-rust) y [aws-config](https://github.com/awslabs/aws-sdk-rust) (Licencia Apache-2.0):** SDK oficial de AWS para interactuar con sistemas de almacenamiento de objetos compatibles con S3 (como MinIO o AWS S3).
*   **[scraper](https://github.com/causal-agent/scraper) (Licencia MIT):** Biblioteca para el parseo estático y consulta CSS sobre el árbol DOM HTML.
*   **[tokenizers](https://github.com/huggingface/tokenizers) (Licencia Apache-2.0):** Implementación nativa de tokenización de Hugging Face para el análisis local de texto.
*   **[Burn](https://burn.dev/) (Licencia MIT / Apache-2.0):** Framework nativo de Deep Learning en Rust utilizado para inferencia de modelos en el núcleo del crawler.
*   **[Reqwest](https://github.com/seanmonstar/reqwest) (Licencia MIT / Apache-2.0):** Cliente HTTP asíncrono utilizado para la descarga de documentos y peticiones web de control.
*   **[sha2](https://github.com/RustCrypto/hashes) (Licencia MIT / Apache-2.0):** Implementación criptográfica de SHA-256 para verificación de integridad de URLs y deduplicación.
*   **[uuid](https://github.com/uuid-rs/uuid) (Licencia MIT / Apache-2.0):** Generador de identificadores únicos universales (UUID v4) para las tareas de ingesta.
*   **[Serde](https://serde.rs/) y [Serde_JSON](https://github.com/serde-rs/json) (Licencia MIT / Apache-2.0):** Framework universal para la serialización y deserialización de estructuras en formato JSON.
*   **[hf-hub](https://github.com/huggingface/hf-hub) (Licencia MIT / Apache-2.0):** Cliente ligero en Rust para interactuar con repositorios y modelos de Hugging Face.
*   **[Anyhow](https://github.com/dtolnay/anyhow) (Licencia MIT / Apache-2.0):** Caja idiomática para el control y propagación ágil de errores en Rust.

---

## 🌐 Navegación y Evasión de Bloqueos (Worker Node.js)

El subproceso encargado de la navegación interactiva y el bypass de Cloudflare utiliza las siguientes dependencias del ecosistema JavaScript/Node.js:

*   **[Playwright](https://playwright.dev/) (Licencia Apache-2.0):** Motor de automatización y orquestación de navegadores Chromium en modo Headless.
*   **[Playwright-Extra](https://github.com/berstend/puppeteer-extra/tree/master/packages/playwright-extra) (Licencia MIT):** Framework modular para soporte de plugins en Playwright.
*   **[Puppeteer-Extra-Plugin-Stealth](https://github.com/berstend/puppeteer-extra/tree/master/packages/puppeteer-extra-plugin-stealth) (Licencia MIT):** Mecanismos de evasión activa de firmas de bot y perfiles automatizados.
*   **[Cloudscraper](https://github.com/codemanki/cloudscraper) (Licencia MIT):** Cliente HTTP con simulación de negociación TLS y bypass para Cloudflare.
*   **[Axios](https://github.com/axios/axios) (Licencia MIT):** Cliente HTTP basado en promesas para peticiones JSON ligeras en Node.js.
*   **[Proxy-Chain](https://github.com/apify/proxy-chain) (Licencia MIT):** Herramienta para enrutar tráfico a través de proxies y retransmitir túneles.
*   **[Tough-Cookie](https://github.com/salesforce/tough-cookie) (Licencia BSD-3-Clause):** Parser y almacenamiento persistente (Cookie Jar) compatible con RFC 6265.
*   **[Turndown](https://github.com/mixmark-io/turndown) (Licencia MIT):** Biblioteca asíncrona para convertir código HTML en Markdown limpio.
*   **[Turndown-Plugin-GFM](https://github.com/mixmark-io/turndown-plugin-gfm) (Licencia MIT):** Plugin extensor de Turndown para dar soporte a GitHub Flavored Markdown.

---

## 🧱 Componentes del Ecosistema B-GUST

Este microservicio se apoya en componentes compartidos del ecosistema **B-GUST**, publicados en GitHub bajo **Business Source License 1.1** (los mismos componentes están disponibles como rutas relativas en un checkout local del monorepo):

*   **[bgustdown](https://github.com/B-GUST/bgustdown) (Licencia BSL 1.1 — checkout local: `../bgustdown`):** Conversor de documentos de oficina (**DOCX, ODT, XLSX, CSV, PDF**) a Markdown limpio. **No** es un motor de descarga: normaliza los documentos ya obtenidos por el crawler en Markdown limpio para su posterior persistencia y análisis. Forma parte del grafo de dependencias resuelto de este crate.
*   **[bgustscraper](https://github.com/B-GUST/bgustscraper) (Licencia BSL 1.1 — checkout local: `../bgustscraper`):** Motor de extracción y *scrap* semántico. Aporta el worker de navegación con renderizado JS y evasión anti-bot, y su capa de deduplicación, al crawler y al servidor MCP.

---

Agradecemos profundamente el esfuerzo incansable de los mantenedores y contribuidores de todos estos proyectos libres que hacen viable el desarrollo robusto y legal de `bgustcrawler`.
