import { create } from 'zustand';

export interface Node {
  id: number;
  name: string;
  x: number;
  y: number;
  state: 'active' | 'failed' | 'partitioned';
  isRaft: boolean;
  role?: string;
  term?: number;
}

export interface Link {
  id: number;
  src: number;
  dst: number;
  utilization: number;
  latency: number;
  bandwidth: number; // Mbps
  isUp: boolean;
}

export interface RaftNodeState {
  nodeId: number;
  role: string;
  term: number;
  leaderId?: number;
  logLength: number;
}

interface SimulationState {
  initialized: boolean;
  isRunning: boolean;
  speed: number;
  nodes: Node[];
  links: Link[];
  raftStates: RaftNodeState[];
  timestamp: number;
  simulation: any | null;

  // Actions
  initSimulation: () => Promise<void>;
  start: () => void;
  stop: () => void;
  setSpeed: (speed: number) => void;
  addNode: (name: string, x: number, y: number, isRaft: boolean) => number;
  addLink: (srcId: number, dstId: number, latencyMs: number, bandwidthMbps: number) => boolean;
  tick: () => void;
}

// Dynamic import for WASM
let wasmModule: any = null;

async function loadWasm() {
  if (wasmModule) return wasmModule;
  try {
    wasmModule = await import('nexus-wasm');
    return wasmModule;
  } catch (e) {
    console.warn('WASM module not available, using mock implementation');
    return null;
  }
}

export const useSimulationStore = create<SimulationState>((set, get) => ({
  initialized: false,
  isRunning: false,
  speed: 1.0,
  nodes: [],
  links: [],
  raftStates: [],
  timestamp: 0,
  simulation: null,

  initSimulation: async () => {
    const wasm = await loadWasm();
    let sim = null;

    if (wasm) {
      // Dynamic import gets { Simulation } as named export
      const module = await import('nexus-wasm');
      if (module.Simulation) {
        sim = new module.Simulation();
      }
    }

    set({
      simulation: sim,
      initialized: true,
    });
  },

  start: () => {
    const { simulation } = get();
    if (simulation) {
      simulation.start();
      set({ isRunning: true });
    } else {
      // Mock: just set running state
      set({ isRunning: true });
    }
  },

  stop: () => {
    const { simulation } = get();
    if (simulation) {
      simulation.stop();
    }
    set({ isRunning: false });
  },

  setSpeed: (speed: number) => {
    const { simulation } = get();
    if (simulation) {
      simulation.set_speed(speed);
    }
    set({ speed });
  },

  addNode: (name: string, x: number, y: number, isRaft: boolean) => {
    const { simulation, nodes } = get();

    if (simulation) {
      const nodeId = simulation.create_node(name, x, y, isRaft);
      const newNode = {
        id: nodeId,
        name,
        x,
        y,
        state: 'active' as const,
        isRaft,
      };
      set({ nodes: [...nodes, newNode] });
      return nodeId;
    } else {
      // Mock implementation for demo without WASM
      const nodeId = Date.now();
      const newNode = {
        id: nodeId,
        name,
        x,
        y,
        state: 'active' as const,
        isRaft,
        role: isRaft ? 'Follower' : undefined,
        term: 0,
      };
      set({ nodes: [...nodes, newNode] });
      return nodeId;
    }
  },

  addLink: (srcId: number, dstId: number, latencyMs: number, bandwidthMbps: number) => {
    const { simulation, links } = get();

    if (simulation) {
      try {
        simulation.create_link(srcId, dstId, 'wired', latencyMs, bandwidthMbps);
        const linkId = Date.now();
        set({
          links: [...links, {
            id: linkId,
            src: srcId,
            dst: dstId,
            utilization: 0,
            latency: latencyMs,
            bandwidth: bandwidthMbps,
            isUp: true,
          }]
        });
        return true;
      } catch (e) {
        console.error('Failed to create link:', e);
        return false;
      }
    } else {
      // Mock implementation
      const linkId = Date.now();
      set({
        links: [...links, {
          id: linkId,
          src: srcId,
          dst: dstId,
          utilization: 0,
          latency: latencyMs,
          bandwidth: bandwidthMbps,
          isUp: true,
        }]
      });
      return true;
    }
  },

  tick: () => {
    const { simulation, speed } = get();

    if (simulation) {
      const snapshot = simulation.tick(1000 / speed);

      set({
        nodes: snapshot.nodes.map((n: any) => ({
          id: n.id,
          name: n.name,
          x: n.position.x,
          y: n.position.y,
          isRaft: n.is_raft,
          state: 'active',
        })),
        links: snapshot.links.map((l: any) => ({
          id: l.id,
          src: l.src,
          dst: l.dst,
          utilization: l.utilization,
          latency: 0,
          bandwidth: 100, // Default, or derive from snapshot if available
          isUp: l.is_up,
        })),
        raftStates: snapshot.raft_states,
        timestamp: snapshot.timestamp,
      });
    } else {
      // Mock: increment timestamp
      set({ timestamp: get().timestamp + 1000 });
    }
  },
}));
