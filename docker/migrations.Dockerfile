# Builds diesel_cli once, then runs pending migrations against Postgres.
FROM rust:1-slim-bookworm AS builder
RUN apt-get update \
    && apt-get install -y --no-install-recommends libpq-dev pkg-config \
    && rm -rf /var/lib/apt/lists/*
RUN cargo install diesel_cli --no-default-features --features postgres --locked

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends libpq5 ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/local/cargo/bin/diesel /usr/local/bin/diesel
WORKDIR /app
COPY diesel.toml ./
COPY migrations ./migrations
CMD ["diesel", "migration", "run"]
