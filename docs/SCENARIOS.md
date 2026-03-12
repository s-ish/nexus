# Nexus Demo Scenarios

Ready-to-run demonstrations of distributed systems concepts.

## Scenarios

### 1. Raft Leader Election

**Objective:** Demonstrate how Raft nodes elect a leader through voting.

**Setup:**
- 5 nodes (all Raft participants)
- Fully connected mesh network
- No failures

**What you'll see:**
- All nodes start as followers
- After election timeout, one becomes candidate
- Candidate requests votes
- If it receives majority, becomes leader
- Leader sends heartbeats to maintain authority
- Nodes that lose election become followers again

**Educational Points:**
- Randomized timeouts prevent split votes
- Majority requirement ensures single leader
- Term numbers prevent split-brain

---

### 2. Network Partition & Recovery

**Objective:** Show how Raft maintains safety during network partitions.

**Setup:**
- 7-node Raft cluster
- 5 nodes on "Region A", 2 on "Region B"
- Initially all links active

**What you'll see:**
1. Region A has 5 nodes (majority)
2. Region B has 2 nodes (minority)
3. If partition occurs (break link between regions):
   - Region A can still elect leader (5 nodes = majority)
   - Region B cannot elect leader (2 nodes < majority)
4. When partition heals:
   - Leader from Region A continues
   - Region B nodes learn of new term and follow

**Educational Points:**
- CAP theorem: Partition tolerance requires sacrifice
- Raft guarantees safety: at most one leader at any term
- Minority partition loses ability to commit writes
- Split-brain prevention

---

### 3. Cascading Failures

**Objective:** Demonstrate failure propagation in distributed systems.

**Setup:**
- Frontend → API Gateway → 3 Microservices → Database
- Each service is a Raft cluster
- Service dependencies (A calls B, B calls C)

**What you'll see:**
- Mark database node as failed
- Database writes fail
- Microservice B accumulates errors
- Circuit breakers may trip
- API gateway throttles
- Frontend shows error (with retry logic)

**Educational Points:**
- Failure domains
- Cascading vs containment
- Circuit breakers & bulkheads
- Observability (traces show the failure path)

---

### 4. CAP Theorem Tradeoffs

**Objective:** Explore the CAP theorem with tunable parameters.

**Setup:**
- Key-value store with Raft replication
- Configurable consistency level
- Network partition simulation

**Scenarios to try:**

**CA (Consistency + Availability - no partition):**
- All nodes connected
- Strong consistency
- All writes succeed

**CP (Consistency + Partition Tolerance):**
- Partition occurs
- Majority partition continues
- Minority partition rejects writes
- Consistency maintained, availability reduced

**AP (Availability + Partition Tolerance):**
- Use weaker consistency (e.g., Dynamo-style quorum)
- Writes succeed in both partitions
- May have conflicts (divergent state)
- Availability preserved

**Educational Points:**
- You can only have 2 of the 3 guarantees
- Real systems make tradeoffs based on use case
- Financial systems (CP) vs social feeds (AP)

---

### 5. Performance Stress Test

**Objective:** Compare algorithm performance under load.

**Setup:**
- Vary cluster size: 3, 5, 7, 11 nodes
- Fixed message rate (1000 ops/sec)
- Measure: throughput, latency, election time

**What you'll see:**
- Latency increases with cluster size (more messages)
- Throughput increases (more nodes = more capacity) but plateaus
- Election time is stochastic but has upper bounds

**Educational Points:**
- Quorum size = floor(N/2) + 1
- Performance scales linearly to a point
- Network congestion from wide-area replication

---

### 6. Paxos vs Raft Comparison (Coming Soon)

**Objective:** See the differences between consensus algorithms.

**Setup:**
- Two identical clusters
- One running Raft, one running Paxos
- Same workload

**Educational Points:**
- Paxos is more flexible but harder to understand
- Raft prioritizes understandability
- Both provide same safety guarantees

---

## Building Custom Scenarios

### Scenario Definition

Create a scenario by:
1. Define initial topology
2. Set node configurations
3. Define triggers/events (e.g., "after 5s, break link 7")
4. Set success conditions

### JSON Format

```json
{
  "name": "My Scenario",
  "description": "...",
  "initial": {
    "nodes": [...],
    "links": [...],
    "raft": {...}
  },
  "events": [
    { "time": 5000, "action": "break-link", "linkId": 123 },
    { "time": 8000, "action": "inject-failure", "nodeId": 456 }
  ],
  "assertions": [
    { "at": 10000, "condition": "leader-elected", "nodeId": 789 }
  ]
}
```

### Running a Scenario

```typescript
import { loadScenario, runScenario } from '@nexus/scenarios';

const scenario = await loadScenario('network-partition.json');
const result = await runScenario(scenario, {
  realTime: true,
  speed: 2.0,
});
console.log('Scenario completed:', result.success);
```

---

## Submission for Harvard / FAANK

When submitting this project:

1. **Record a 2-minute video** showing:
   - Building a topology
   - Adding Raft nodes
   - Triggering a partition
   - Observing leader election and recovery
   - Showing the metrics dashboard

2. **Write a blog post** explaining:
   - Why distributed systems are hard
   - How Raft works (at a high level)
   - The tradeoffs you made (WASM vs pure JS, D3 vs Three.js)
   - What you learned while building

3. **Highlight in your resume:**
   ```
   Nexus - Distributed Systems Visualization Platform
   - Built Rust → WASM simulation engine with ECS architecture
   - Implemented Raft consensus algorithm with live leader election
   - Created interactive D3.js network graph with drag-and-drop
   - Designed real-time metrics dashboard (>10k nodes @ 60 FPS)
   - Monorepo architecture with React + TypeScript + Zustand
   ```

4. **Prepare for interviews:**
   - Be ready to explain Raft at the whiteboard
   - Discuss performance optimizations (why WASM?)
   - Talk about architectural decisions
   - Have opinions on scaling to production

---

## FAQ

**Q: Can I use this for production monitoring?**
A: Not yet. This is a visualization/educational tool. For production, consider Prometheus + Grafana, Honeycomb, etc.

**Q: How accurate is the simulation?**
A: The networking model includes latency, jitter, bandwidth, and packet loss. The Raft implementation is correct per the original paper. However, real distributed systems have more edge cases.

**Q: Why Rust → WASM?**
A: For deterministic simulation and performance. JavaScript can't handle 10k+ nodes comfortably. WASM lets us write performance-critical code safely.

**Q: Can I add my own algorithms?**
A: Yes! The ECS architecture is designed to be extensible. Create a new System that operates on your component types.

---

*For more information, see the main [README.md](../README.md)*
