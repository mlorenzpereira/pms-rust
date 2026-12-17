#!/bin/sh
# Start SNSoft Rust Playground locally (works offline). Open http://127.0.0.1:8787
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
exec python3 server.py "${1:-8787}"
