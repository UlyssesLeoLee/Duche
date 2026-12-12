FROM rust:1.98-bookworm AS builder
RUN apt-get update && apt-get install -y --no-install-recommends protobuf-compiler libprotobuf-dev && rm -rf /var/lib/apt/lists/*
WORKDIR /workspace
COPY . .
RUN cargo build --release -p nemesis-server --bin ice-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
RUN useradd --system --uid 10001 --create-home duche
COPY --from=builder /workspace/target/release/ice-server /usr/local/bin/duche-game-server
USER 10001:10001
ENV DUCHE_AGONES_ENABLED=1 \
    DUCHE_SINGLE_MATCH=1 \
    DUCHE_REQUIRE_JOIN_TICKET=1 \
    DUCHE_CLOUD_ACCOUNT_MODE=1 \
    DUCHE_MCP_ENABLED=0 \
    DUCHE_ICE_BIND=0.0.0.0:7411 \
    DUCHE_RANK_DB=/tmp/duche-accounts.json
EXPOSE 7411/tcp
ENTRYPOINT ["/usr/local/bin/duche-game-server"]