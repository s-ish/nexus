# Nexus Project Memory

## Project Overview
Nexus is a distributed systems playground - an interactive visualization platform for distributed algorithms (Raft consensus, networking, fault tolerance). Built with React + TypeScript frontend and Rust → WASM simulation engine.

## Key Architecture Decisions

- **ECS (Entity Component System)**: Used for simulation flexibility and cache efficiency
- **Rust → WASM**: Deterministic simulation, 10k+ nodes @ 60fps, zero-cost abstractions
- **Monorepo**: npm workspaces for unified build, Rust workspace for crates
- **D3 + Three.js**: Dual visualization modes (2D D3 graphs + 3D Three.js scenes)
- **Zustand**: Lightweight state management, no boilerplate

## Project Structure

```
nexus/
├── crates/
│   ├── core/        # ECS foundation (Entity, Component, World, Event)
│   ├── raft/        # Raft consensus (leader election, log replication)
│   ├── network/     # Topology (nodes, links, routing, partitions)
│   ├── tracing/     # Distributed traces (spans, traces)
│   └── wasm/        # WASM bindings to JS
├── packages/        # Optional component libraries
├── apps/playground/ # React app (main UI)
└── docs/            # Scenarios, deployment guides
```

## Tech Stack Details

**Frontend:**
- React 18 + TypeScript + Vite
- D3.js (force-directed graphs)
- Three.js + @react-three/fiber (3D)
- TailwindCSS (utility-first styling)
- Zustand (state)
- Lucide React (icons)

**Simulation Engine:**
- Rust 1.70+
- ECS with archetype storage
- Event queues with deterministic ordering
- Persistent + volatile state separation

**Build:**
- wasm-pack / cargo for WASM
- Vite for hot module replacement
- npm workspaces

## Sim vs Frontend Interface

The simulation store in `apps/playground/src/store/simulationStore.ts` provides:
- `addNode(name, x, y, isRaft)` - creates node in WASM + updates frontend state
- `addLink(src, dst, latency, bandwidth)` - connects nodes
- `tick()` - advances simulation by delta
- `start()/stop()` - controls playback

The WASM `Simulation` class (in `crates/wasm`) exposes:
- `create_node()` - creates node in Rust world
- `create_link()` - adds network connection
- `tick()` - returns `SimulationSnapshot` with current state

## Demo Scenarios Implemented

1. **Raft Leader Election** - 5 fully-connected Raft nodes
2. **Network Partition** - 7 nodes split into two regions
3. **Cascading Failures** - Microservices + database dependencies
4. **CAP Theorem** - 3-node KV store with tunability
5. **Performance Stress Test** - Compare different cluster sizes

Scenarios auto-populate the topology when launched via UI.

## Current State

### Completed
- [x] Core ECS engine (Entity, Component, World, System)
- [x] Raft consensus algorithm (full implementation)
- [x] Network topology simulation (nodes, links, routing, partitions)
- [x] WASM bindings (exposing Rust to JS)
- [x] React frontend scaffold
- [x] D3 network visualization (drag nodes, force simulation)
- [x] Raft state visualization (leader/follower/candidate)
- [x] Metrics dashboard (throughput, latency, availability)
- [x] Control panel (play/pause, speed, step)
- [x] Interactive topology builder (add nodes/links)
- [x] Demo scenarios (4 ready, extensible)
- [x] Documentation (README, QUICKSTART, SCENARIOS, DEPLOYMENT)

### In Progress / Missing
- [ ] Actual WASM build integration (currently mock mode works)
- [ ] 3D Three.js viewer (placeholder exists)
- [ ] Real trace visualization (mock data shown)
- [ ] WebSocket real-time updates (currently manual tick)
- [ ] Paxos algorithm (architecture supports adding it)
- [ ] Test suite (unit tests for Rust, vitest for JS)
- [ ] ESLint/prettier configuration
- [ ] CI/CD (GitHub Actions)

## Known Issues

1. **WASM not built by default** - Requires Rust toolchain. App falls back to mock mode.
2. **Simulation state divergence** - Frontend Zustand store diverges from WASM store when using mock mode.
3. **No routing protocol simulation yet** - Network topology exists but routing (OSPF/etc) not implemented.
4. **Trace viewer shows mock data** - Distributed tracing infrastructure present but no simulation.
5. **3D viewer placeholder** - Three.js scaffolding done but not connected to data.

## How to Add New Algorithms

The ECS architecture makes adding new algorithms straightforward:

1. Create component(s) in a new crate or `crates/core`
2. Create a system that processes entities with those components
3. Register system in `World`
4. WASM: expose functions to create entities with components
5. Frontend: add UI to configure and visualize

Example: To add Paxos:
- Create `crates/paxos` with `PaxosNode` component, `Prepare/Accept` messages
- Implement `PaxosSystem` that runs the algorithm
- Hook into WASM `Simulation` to spawn Paxos nodes
- Add visualization tab for Paxos state

## Building & Running

```bash
# Full build (Rust → WASM + frontend)
./build-all.sh

# Or just frontend (WASM optional)
npm install
npm run dev
```

## Memory Tips for Future Work

- The ECS pattern is working well - keep using it for new algorithms
- Component storage uses HashMap by TypeId - consider archetype optimization for 10k+ nodes
- Current `NetworkTopology` adjacency uses HashMap<NodeId, Vec> - good for sparse graphs
- WASM messages should be zero-copy where possible (use shared memory)
- For performance, batch component queries instead of per-entity
- Consider spatial indexing (quadtree) for large network layouts

## Key Files Reference

| Component | File |
|-----------|------|
| ECS Core | `crates/core/src/world.rs` |
| Raft Node | `crates/raft/src/node.rs` |
| Network Topology | `crates/network/src/topology.rs` |
| WASM Bindings | `crates/wasm/src/lib.rs` |
| Zustand Store | `apps/playground/src/store/simulationStore.ts` |
| D3 Visualization | `apps/playground/src/components/visualization/NetworkGraph.tsx` |
| Control Panel | `apps/playground/src/components/controls/ControlPanel.tsx` |
| Raft Panel | `apps/playground/src/components/raft/RaftVisualization.tsx` |

## Design Patterns Used

- **ECS (Entity Component System)**: Simulation flexibility
- **Singleton (WASM module)**: Single simulation instance
- **Observer (event queue)**: Systems react to events
- **Builder (TopologyBuilder)**: Fluent topology construction
- **Store (Zustand)**: React state management
- **Forward Refs (D3 + React)**: Imperative D3 in declarative React
