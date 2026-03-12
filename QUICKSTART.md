# Nexus Quick Start Guide

Get up and running with Nexus in 5 minutes.

## Prerequisites

- **Node.js** 18+ ([Download](https://nodejs.org/))
- **Rust** (optional, for WASM performance) - [rustup.rs](https://rustup.rs/)
- **Git**

## 1. Clone & Install

```bash
git clone https://github.com/yourusername/nexus.git
cd nexus

# Install frontend dependencies
npm install

# Optional: Install Rust toolchain for WASM
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

## 2. Build WASM (Optional)

```bash
# Build Rust simulation engine to WebAssembly
npm run build:wasm

# Output goes to: apps/playground/public/nexus-wasm/
```

**Note:** If you skip this step, the app will run in "mock mode" with simulated data.

## 3. Start Development Server

```bash
npm run dev
```

Open [http://localhost:3000](http://localhost:3000) in your browser.

## 4. Your First Scenario

1. Click **"Add Raft"** on the left panel to add 3-5 Raft nodes
2. Click **"Add Host"** to add regular network nodes
3. Switch to **2D/3D** view (top-right)
4. Press **Play** (▶️) in the control bar
5. Watch the **Raft Cluster** panel on the right:
   - A leader should be elected
   - Term counter increments
   - Followers acknowledge leader

## 5. Launch a Demo Scenario

In the **Demo Scenarios** section:

- **Raft Leader Election** (beginner) - See consensus happen live
- **Network Partition** (intermediate) - Break a link, watch healing
- **Cascading Failures** (advanced) - Complex microservice topology
- **CAP Theorem** (intermediate) - Tradeoffs in action

Click **Launch Scenario** to auto-populate the topology.

## 6. Experiment!

### Add Links

1. Select a source node (click "Link" button)
2. Select destination node
3. Set latency and bandwidth
4. Click "Create Link"

### Control Simulation

- **Play/Pause** - Start/stop simulation
- **Speed presets** - 0.5x, 1x, 2x, 5x, 10x
- **Step** - Advance one tick manually

### Monitor Metrics

Right sidebar shows:
- Throughput (messages/sec)
- Latency (ms)
- Network availability (%)
- Uptime counter

## 7. Next Steps

### Explore Code
- Main app: `apps/playground/src/App.tsx`
- UI components: `apps/playground/src/components/`
- Zustand store: `apps/playground/src/store/simulationStore.ts`
- WASM bindings: `crates/wasm/src/lib.rs`
- Raft engine: `crates/raft/src/node.rs`

### Try Building from Scratch
```bash
# Clean rebuild
rm -rf node_modules apps/playground/node_modules
npm install

# Format Rust code
cargo fmt

# Run Rust tests
cargo test --manifest-path crates/raft/Cargo.toml

# TypeScript check
npx tsc --noEmit
```

### Deploy
See [DEPLOYMENT.md](./DEPLOYMENT.md) for Vercel/Netlify/Docker instructions.

## Troubleshooting

### "WASM module not available"
That's okay! The app runs in mock mode. Build WASM for full performance.

### "Module not found: 'nexus-wasm'"
Frontend expects WASM in `public/nexus-wasm/`. Either:
1. Run `npm run build:wasm`
2. Remove the import to use mock mode only

### Port 3000 already in use
The dev server will auto-increment. Or run `pkill -f vite`.

### Rust compilation errors
Update Rust:
```bash
rustup update
rustup target add wasm32-unknown-unknown
```

### D3/Three.js errors
Make sure you installed all deps:
```bash
npm install
```

## What Now?

1. Read [SCENARIOS.md](./SCENARIOS.md) for in-depth explanations
2. Browse the code to understand architecture
3. Add your own algorithms (Paxos? Gossip?)
4. Deploy and share with your network

## Need Help?

- Open an issue: https://github.com/yourusername/nexus/issues
- Email: yourname@example.com

---

**Ready for admissions/recruiters?** See the main [README.md](../README.md) for talking points!
