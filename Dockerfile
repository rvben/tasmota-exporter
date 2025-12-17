# Build stage
FROM rust:alpine AS builder

# Install build dependencies
RUN apk add --no-cache musl-dev openssl-dev openssl-libs-static pkgconfig

WORKDIR /app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src

# Build the application
RUN cargo build --release

# Runtime stage
FROM alpine:3.19

# Install runtime dependencies
RUN apk add --no-cache ca-certificates

# Copy the binary from builder
COPY --from=builder /app/target/release/tasmota-exporter /usr/local/bin/tasmota-exporter

# Create non-root user
RUN adduser -D -u 1000 exporter
USER exporter

# Expose metrics port
EXPOSE 9503

# Set default environment variables
ENV RUST_LOG=info
ENV METRICS_PORT=9503

ENTRYPOINT ["tasmota-exporter"]