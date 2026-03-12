#!/bin/bash

# Full build script for Nexus

set -e

echo "🚀 Building Nexus Distributed Systems Playground"
echo ""

# Build Rust crates
echo "🔨 Building Rust crates..."
cd crates/core && cargo build --release
cd ../raft && cargo build --release
cd ../network && cargo build --release
cd ../wasm && cargo build --target wasm32-unknown-unknown --release
cd ../../

echo ""
echo "📦 Building WASM bindings (requires wasm-pack)..."
if command -v wasm-pack &> /dev/null; then
    (cd crates/wasm && wasm-pack build --target web --out-dir ../apps/playground/public/nexus-wasm --release)
    echo "✅ WASM built successfully"
else
    echo "⚠️  wasm-pack not found. Install with: cargo install wasm-pack"
    echo "   Frontend will run in mock mode without WASM engine."
fi

echo ""
echo "📦 Installing frontend dependencies..."
npm install

echo ""
echo "✅ Build complete!"
echo ""
echo "To start development:"
echo "  npm run dev"
echo ""
echo "To run tests:"
echo "  npm test"
