#!/bin/bash

# Build and run release version of Leptos Axum workspace app

set -e

echo "Building release version..."
cargo leptos build --release

echo "Setting environment variables..."
export LEPTOS_OUTPUT_NAME="start-axum-workspace"
export LEPTOS_SITE_ROOT="target/site"
export LEPTOS_SITE_PKG_DIR="pkg"
export LEPTOS_SITE_ADDR="127.0.0.1:3000"

echo "Starting server..."
./target/release/server
