.PHONY: all build test clean run docker-build docker-push release-patch release-minor release-major lint fmt check msrv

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

# Releases are cut by vership: it bumps Cargo.toml and Cargo.lock, writes the
# changelog, runs the checks, then tags and pushes.
release-patch:
	vership bump patch

release-minor:
	vership bump minor

release-major:
	vership bump major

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
