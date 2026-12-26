.PHONY: all build test clean run docker-build docker-push release lint fmt check msrv

# Minimum supported Rust version, read from Cargo.toml.
MSRV := $(shell sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml)

# Variables
BINARY_NAME := tasmota-exporter
DOCKER_IMAGE := ghcr.io/rvben/tasmota-exporter
VERSION := $(shell grep "^version" Cargo.toml | sed 's/.*= "\(.*\)"/\1/')

# Default target
all: build

# Build the binary
build:
	cargo build --release

# Run tests
test:
	cargo test

# Clean build artifacts
clean:
	cargo clean

# Run the exporter locally
run:
	RUST_LOG=info cargo run

# Run with example device
run-example:
	RUST_LOG=info TASMOTA_DEVICES=192.0.2.100 cargo run

# Docker build
docker-build:
	docker build -t $(DOCKER_IMAGE):$(VERSION) .
	docker tag $(DOCKER_IMAGE):$(VERSION) $(DOCKER_IMAGE):latest

# Docker push
docker-push: docker-build
	docker push $(DOCKER_IMAGE):$(VERSION)
	docker push $(DOCKER_IMAGE):latest

# Create a new release
release: lint test
	@echo "Creating release v$(VERSION)..."
	git tag -a v$(VERSION) -m "Release version $(VERSION)"
	git push origin v$(VERSION)

# Lint the code
lint:
	cargo clippy -- -D warnings

# Format the code
fmt:
	cargo fmt

# Check formatting
check:
	cargo fmt -- --check
	cargo clippy -- -D warnings

# Check that the crate builds with the declared minimum supported Rust version.
msrv:
	cargo +$(MSRV) check --locked --all-targets
