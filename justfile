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

# Install for the current user under ~/.local
install: build
    install -Dm755 target/release/michi-calc ~/.local/bin/michi-calc
    install -Dm644 dist/michi-calc.desktop ~/.local/share/applications/michi-calc.desktop
    install -Dm644 assets/logo.svg ~/.local/share/icons/hicolor/scalable/apps/michi-calc.svg
    install -Dm644 assets/logo-symbolic-white.svg ~/.local/share/icons/hicolor/symbolic/apps/michi-calc-symbolic.svg
