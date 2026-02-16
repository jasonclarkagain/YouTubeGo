# Multi-stage build for ContentGuard AI
FROM rust:1.75-slim-bookworm AS builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /build

# Copy Cargo files first for better caching
COPY Cargo.toml Cargo.lock ./

# Create dummy main.rs to cache dependencies
RUN mkdir -p src && echo 'fn main() {}' > src/main.rs

# Build dependencies (this will be cached)
RUN cargo build --release 2>/dev/null || true

# Copy actual source code
COPY src ./src

# Build the actual binary
RUN touch src/main.rs && cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim AS runtime

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    ffmpeg \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN groupadd -r contentguard && useradd -r -g contentguard contentguard

# Create directories
RUN mkdir -p /app/data /app/models /app/policies /tmp/contentguard \
    && chown -R contentguard:contentguard /app /tmp/contentguard

# Copy binary from builder
COPY --from=builder /build/target/release/contentguard /app/contentguard

# Set permissions
RUN chmod +x /app/contentguard

# Switch to non-root user
USER contentguard

# Set working directory
WORKDIR /app

# Expose API port
EXPOSE 8080

# Default command
ENTRYPOINT ["/app/contentguard"]
