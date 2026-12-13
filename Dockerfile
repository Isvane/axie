FROM lukemathwalker/cargo-chef:latest-rust-bookworm AS chef
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends \
    cmake \
    perl \
    clang \
    libclang-dev \
    && rm -rf /var/lib/apt/lists/*

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

COPY . .
RUN cargo build --release --workspace --bin axie --bin proxy

FROM debian:bookworm-slim AS runtime
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    tzdata \
    && rm -rf /var/lib/apt/lists/*

COPY ./public /app/public
COPY ./rbac_model.conf /app/rbac_model.conf
COPY ./rbac_policy.csv /app/rbac_policy.csv

COPY --from=builder /app/target/release/axie /app/axie
COPY --from=builder /app/target/release/proxy /app/proxy

EXPOSE 3000 8080

ENV RUST_LOG="warn,axie=info"

CMD ["./axie"]
