set shell := ["bash", "-euo", "pipefail", "-c"]

# List recipes
default:
    @just --list

# Build the app (release)
build:
    cargo build --release

# Run the app from this checkout (release)
run: build
    ./target/release/michi-calc

# Run the app (debug build)
dev:
    cargo run

# Run every test
test:
    cargo test
