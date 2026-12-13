# --- Build ---
# TARGETARCH rend le build portable : arm64 en local (Mac), amd64 pour Azure
# (docker buildx build --platform linux/amd64, voir scripts/create-infra.sh)
FROM rust:1.94-alpine AS builder
ARG TARGETARCH
WORKDIR /build
ENV CARGO_INCREMENTAL=0

# aws-lc-sys (dépendance de rustls) compile du C natif : toolchain musl requis
RUN apk add --no-cache build-base cmake perl

# Docker TARGETARCH (arm64/amd64) -> cible Rust (aarch64/x86_64)
RUN case "${TARGETARCH}" in \
      arm64) echo aarch64 ;; \
      amd64) echo x86_64 ;; \
      *)     echo "${TARGETARCH}" ;; \
    esac > /rustarch \
    && rustup target add "$(cat /rustarch)-unknown-linux-musl"

# Cache des dépendances : on ne re-télécharge que si Cargo.* change
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked --target "$(cat /rustarch)-unknown-linux-musl" && rm -rf src

COPY src ./src
RUN touch src/main.rs \
    && cargo build --release --locked --target "$(cat /rustarch)-unknown-linux-musl" \
    && cp "target/$(cat /rustarch)-unknown-linux-musl/release/OnduleoWebApi" /api

# --- Runtime : scratch + binaire statique musl (~15 Mo) ---
FROM scratch
# Certificats racine pour rustls (TLS vers Azure SQL / Entra ID)
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=builder /api /api

USER 10001:10001
EXPOSE 3000
ENV RUST_LOG=info,tower_http=info \
    SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt

# Pas de HEALTHCHECK ici : aucun shell dans scratch. La sonde /healthz se
# configure côté Azure Container Apps (liveness probe HTTP sur le port 3000).
ENTRYPOINT ["/api"]
