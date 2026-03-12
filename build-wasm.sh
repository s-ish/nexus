#!/bin/bash

# Build script for Nexus WASM module

echo "🔨 Building Nexus WASM module..."

cd "$(dirname "$0")/crates/wasm"

# Build WASM with wasm-pack
echo "📦 Building with wasm-pack..."
wasm-pack build --target web --out-dir ../../apps/playground/public/nexus-wasm

# Copy JS glue file
echo "📋 Copying glue code..."
cp pkg/nexus_wasm.js ../../apps/playground/public/nexus-wasm/
cp pkg/nexus_wasm_bg.wasm ../../apps/playground/public/nexus-wasm/

echo "✅ WASM build complete!"
echo "📦 Files placed in apps/playground/public/nexus-wasm/"
