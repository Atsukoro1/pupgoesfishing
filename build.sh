#!/bin/sh
# Builds the game for the browser and the server.
set -e
cd "$(dirname "$0")"
cargo build --release -p pup-client --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/pup_client.wasm web/pup.wasm
cargo build --release -p pup-server
echo "Ready. Start the server with ./target/release/pup-server"
