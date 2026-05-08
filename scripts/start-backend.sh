#!/bin/bash
set -e

source .env 2>/dev/null || true

export DATABASE_URL=\${DATABASE_URL:-"postgresql://screener:screener123@localhost:5432/screener_db"}
export OLLAMA_BASE_URL=\${OLLAMA_BASE_URL:-"http://localhost:11434"}
export OLLAMA_MODEL=\${OLLAMA_MODEL:-"gemma4"}
export RUST_LOG=\${RUST_LOG:-"info"}
export API_PORT=\${API_PORT:-"8080"}

echo "Starting backend di http://localhost:$API_PORT ..."
cd backend

if command -v cargo-watch &> /dev/null; then
    cargo watch -x "run --bin api" -w crates/
else
    cargo run --bin api
fi
