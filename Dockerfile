# syntax=docker/dockerfile:1

# --- Stage 1: Build headless CLI (fast, minimal deps) ---
FROM rust:1-slim-bookworm AS cli-builder
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY templates ./templates
COPY assets ./assets
RUN cargo build --release --locked --no-default-features --bin flash-cli

# --- Stage 2: Build full Linux GUI + CLI (optional: --target gui-builder / export) ---
FROM rust:1-slim-bookworm AS gui-builder
RUN apt-get update && apt-get install -y --no-install-recommends \
        pkg-config \
        libgtk-3-dev \
        libxkbcommon-dev \
        libwayland-dev \
        libgl1-mesa-dev \
        libx11-dev \
        libxi-dev \
        libxrandr-dev \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY templates ./templates
COPY assets ./assets
RUN cargo build --release --locked

# --- Stage 3: Extract Linux binaries to host (`docker build --target export -o ./dist-linux .`) ---
FROM scratch AS export
COPY --from=gui-builder /src/target/release/flash-studio /flash-studio
COPY --from=gui-builder /src/target/release/flash-cli /flash-cli

# --- Stage 4 (Default): Lightweight CLI runtime image with OpenOCD scripts ---
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends \
        openocd \
        ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=cli-builder /src/target/release/flash-cli /usr/local/bin/flash-cli
WORKDIR /work
ENTRYPOINT ["flash-cli"]
CMD ["--help"]
