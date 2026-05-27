FROM rust:1.80-slim as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM node:18-slim
WORKDIR /app
COPY --from=builder /app/target/release/bgustcrawler-cli /usr/local/bin/
COPY --from=builder /app/worker /app/worker
RUN cd /app/worker && npm install --production
CMD ["bgustcrawler-cli"]
