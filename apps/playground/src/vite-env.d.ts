/// <reference types="vite/client" />

declare module 'nexus-wasm' {
  export class Simulation {
    constructor(): void;
    create_node(name: string, x: number, y: number, is_raft: boolean): number;
    create_link(src: number, dst: number, link_type: string, latency_ms: number, bandwidth_mbps: number): void;
    start(): void;
    stop(): void;
    set_speed(speed: number): void;
    tick(delta_us: number): SimulationSnapshot;
  }

  export interface SimulationSnapshot {
    nodes: Array<{
      id: number;
      name: string;
      position: { x: number; y: number };
      is_raft: boolean;
      state: string;
    }>;
    links: Array<{
      id: number;
      src: number;
      dst: number;
      utilization: number;
      is_up: boolean;
    }>;
    raft_states: Array<{
      node_id: number;
      role: string;
      term: number;
      leader_id?: number;
      log_len: number;
    }>;
    timestamp: number;
    is_running: boolean;
  }

  export const get_version: () => string;
}
