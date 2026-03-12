import { useSimulationStore } from '@/store/simulationStore';

export interface Scenario {
  id: string;
  name: string;
  description: string;
  icon: string;
  difficulty: 'beginner' | 'intermediate' | 'advanced';
  setup: () => void;
}

const scenarios: Scenario[] = [
  {
    id: 'raft-election',
    name: 'Raft Leader Election',
    description: 'Watch nodes discover each other and elect a leader through voting rounds',
    icon: '👑',
    difficulty: 'beginner',
    setup: () => {
      const store = useSimulationStore.getState();

      // Clear existing
      // store.nodes.forEach(n => {/* cleanup if needed */});
      // store.links.forEach(l => {/* cleanup */});

      // Create 5 Raft nodes in a cluster
      const node1 = store.addNode('Raft-1', 200, 200, true);
      const node2 = store.addNode('Raft-2', 300, 200, true);
      const node3 = store.addNode('Raft-3', 400, 200, true);
      const node4 = store.addNode('Raft-4', 250, 300, true);
      const node5 = store.addNode('Raft-5', 350, 300, true);

      // Fully connect all nodes
      store.addLink(node1, node2, 10, 100);
      store.addLink(node1, node3, 10, 100);
      store.addLink(node1, node4, 10, 100);
      store.addLink(node1, node5, 10, 100);
      store.addLink(node2, node3, 10, 100);
      store.addLink(node2, node4, 10, 100);
      store.addLink(node2, node5, 10, 100);
      store.addLink(node3, node4, 10, 100);
      store.addLink(node3, node5, 10, 100);
      store.addLink(node4, node5, 10, 100);

      console.log('✅ Raft election scenario loaded');
    },
  },
  {
    id: 'network-partition',
    name: 'Network Partition',
    description: 'Simulate split-brain scenarios and see how Raft maintains consistency',
    icon: '🔗',
    difficulty: 'intermediate',
    setup: () => {
      const store = useSimulationStore.getState();

      // Clear existing
      store.nodes = [];
      store.links = [];

      // Create 7-node cluster split into 2 regions
      // Region A: Nodes 1-5
      const a1 = store.addNode('A-1', 150, 200, true);
      const a2 = store.addNode('A-2', 200, 200, true);
      const a3 = store.addNode('A-3', 250, 200, true);
      const a4 = store.addNode('A-4', 175, 250, true);
      const a5 = store.addNode('A-5', 225, 250, true);

      // Region B: Nodes 6-7
      const b6 = store.addNode('B-6', 450, 200, true);
      const b7 = store.addNode('B-7', 500, 200, true);

      // Connect within regions (fully connected)
      const connect = (nodes: number[]) => {
        for (let i = 0; i < nodes.length; i++) {
          for (let j = i + 1; j < nodes.length; j++) {
            store.addLink(nodes[i], nodes[j], 10, 100);
          }
        }
      };

      connect([a1, a2, a3, a4, a5]);
      connect([b6, b7]);

      // Cross-region link (single point of failure)
      store.addLink(a1, b6, 50, 50);

      console.log('✅ Network partition scenario loaded');
    },
  },
  {
    id: 'cascading-failures',
    name: 'Cascading Failures',
    description: 'Inject failures and trace propagation through microservices',
    icon: '💥',
    difficulty: 'advanced',
    setup: () => {
      const store = useSimulationStore.getState();

      store.nodes = [];
      store.links = [];

      // Frontend
      const frontend = store.addNode('frontend', 100, 300, false);

      // API Gateway
      const gateway = store.addNode('gateway', 200, 300, false);

      // Microservices
      const serviceA = store.addNode('service-a', 300, 200, false);
      const serviceB = store.addNode('service-b', 300, 300, false);
      const serviceC = store.addNode('service-c', 300, 400, false);

      // Databases (each as Raft cluster of 3)
      const db1 = store.addNode('db1-leader', 450, 200, true);
      const db2 = store.addNode('db1-follower', 500, 200, true);
      const db3 = store.addNode('db1-2', 475, 150, true);

      const db4 = store.addNode('db2-leader', 450, 300, true);
      const db5 = store.addNode('db2-follower', 500, 300, true);
      const db6 = store.addNode('db2-2', 475, 350, true);

      // Connections
      store.addLink(frontend, gateway, 5, 1000);
      store.addLink(gateway, serviceA, 5, 1000);
      store.addLink(gateway, serviceB, 5, 1000);
      store.addLink(gateway, serviceC, 5, 1000);
      store.addLink(serviceA, db1, 10, 1000);
      store.addLink(serviceB, db4, 10, 1000);
      store.addLink(serviceA, db4, 10, 1000);

      // Replication links
      store.addLink(db1, db2, 2, 10000);
      store.addLink(db1, db3, 2, 10000);
      store.addLink(db4, db5, 2, 10000);
      store.addLink(db4, db6, 2, 10000);

      console.log('✅ Cascading failures scenario loaded');
    },
  },
  {
    id: 'cap-theorem',
    name: 'CAP Theorem Demo',
    description: 'Tune consistency, availability, and partition tolerance tradeoffs',
    icon: '⚖️',
    difficulty: 'intermediate',
    setup: () => {
      const store = useSimulationStore.getState();

      store.nodes = [];
      store.links = [];

      // 3-node key-value store
      const node1 = store.addNode('kv-node-1', 200, 200, true);
      const node2 = store.addNode('kv-node-2', 300, 200, true);
      const node3 = store.addNode('kv-node-3', 250, 300, true);

      // Client node
      const client = store.addNode('client', 100, 250, false);

      // Connect all
      store.addLink(client, node1, 5, 1000);
      store.addLink(client, node2, 5, 1000);
      store.addLink(client, node3, 5, 1000);
      store.addLink(node1, node2, 2, 10000);
      store.addLink(node2, node3, 2, 10000);
      store.addLink(node1, node3, 2, 10000);

      console.log('✅ CAP theorem scenario loaded');
    },
  },
];

export function getScenario(id: string): Scenario | undefined {
  return scenarios.find(s => s.id === id);
}

export function getAllScenarios(): Scenario[] {
  return scenarios;
}
