# Stage 1: Build
FROM --platform=$BUILDPLATFORM rust:1.85-slim-bookworm AS builder

ARG TARGETPLATFORM
ARG BUILDPLATFORM

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release && \
    strip target/release/stream-reduce

# Stage 2: Runtime (minimal image)
FROM debian:bookworm-slim

LABEL maintainer="Alkaid Team"
LABEL description="Real-time streaming log aggregator with sliding window statistics"

WORKDIR /app

COPY --from=builder /app/target/release/stream-reduce /usr/local/bin/stream-reduce

ENV TZ=Asia/Shanghai

ENTRYPOINT ["stream-reduce"]
CMD ["--help"]
