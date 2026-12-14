FROM rust:1.88-slim AS builder
WORKDIR /app
RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential cmake pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release

FROM node:18-slim
WORKDIR /app
COPY --from=builder /app/target/release/bgustcrawler-cli /usr/local/bin/
COPY --from=builder /app/worker /app/worker
RUN cd /app/worker && npm install --production
CMD ["bgustcrawler-cli"]
