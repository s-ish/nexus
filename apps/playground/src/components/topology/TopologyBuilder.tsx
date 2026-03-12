import { useState } from 'react';
import { useSimulationStore } from '@/store/simulationStore';
import { Network, Router, Server, Link2 } from 'lucide-react';
import { cn } from '@/lib/utils';

export function TopologyBuilder() {
  const { addNode, addLink, nodes, links } = useSimulationStore();
  const [newNodeName, setNewNodeName] = useState('Node-1');
  const [linkSrc, setLinkSrc] = useState<number | null>(null);
  const [linkDst, setLinkDst] = useState<number | null>(null);
  const [linkLatency, setLinkLatency] = useState(10);
  const [linkBandwidth, setLinkBandwidth] = useState(100);

  const availableNodes = nodes.filter(n => !linkSrc || n.id !== linkSrc);

  const handleAddNode = () => {
    // Random position in a circle for now
    const angle = Math.random() * Math.PI * 2;
    const radius = 100 + Math.random() * 100;
    const x = 200 + Math.cos(angle) * radius;
    const y = 200 + Math.sin(angle) * radius;

    addNode(newNodeName || `Node-${nodes.length + 1}`, x, y, false);
    setNewNodeName(`Node-${nodes.length + 2}`);
  };

  const handleAddRaftNode = () => {
    const angle = Math.random() * Math.PI * 2;
    const radius = 100 + Math.random() * 100;
    const x = 200 + Math.cos(angle) * radius;
    const y = 200 + Math.sin(angle) * radius;

    addNode(`Raft-${nodes.filter(n => n.isRaft).length + 1}`, x, y, true);
  };

  const handleAddLink = () => {
    if (linkSrc !== null && linkDst !== null) {
      addLink(linkSrc, linkDst, linkLatency, linkBandwidth);
      setLinkSrc(null);
      setLinkDst(null);
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-sm font-semibold text-dark-200 mb-3 flex items-center gap-2">
          <Network className="w-4 h-4" />
          Build Topology
        </h3>

        {/* Add nodes */}
        <div className="space-y-3">
          <div>
            <label className="text-xs text-dark-400 mb-1 block">Node Name</label>
            <input
              type="text"
              value={newNodeName}
              onChange={(e) => setNewNodeName(e.target.value)}
              className="w-full px-3 py-2 bg-dark-900 border border-dark-700 rounded-lg text-sm focus:outline-none focus:border-nexus-500"
            />
          </div>

          <div className="flex gap-2">
            <button
              onClick={handleAddNode}
              className="flex-1 flex items-center justify-center gap-2 px-3 py-2 bg-dark-800 hover:bg-dark-700 rounded-lg transition-colors text-sm"
            >
              <Server className="w-4 h-4" />
              Add Host
            </button>
            <button
              onClick={handleAddRaftNode}
              className="flex-1 flex items-center justify-center gap-2 px-3 py-2 bg-nexus-900/30 hover:bg-nexus-800/30 border border-nexus-700/50 rounded-lg transition-colors text-sm text-nexus-300"
            >
              <Router className="w-4 h-4" />
              Add Raft
            </button>
          </div>
        </div>

        {/* Node list */}
        {nodes.length > 0 && (
          <div className="mt-4">
            <label className="text-xs text-dark-400 mb-1 block">Nodes ({nodes.length})</label>
            <div className="space-y-1 max-h-40 overflow-y-auto">
              {nodes.map(node => (
                <div
                  key={node.id}
                  className={cn(
                    "px-3 py-2 rounded text-sm flex items-center justify-between",
                    node.isRaft
                      ? "bg-nexus-900/20 border border-nexus-700/30 text-nexus-200"
                      : "bg-dark-800 border border-dark-700 text-dark-200",
                    linkSrc === node.id && "ring-2 ring-nexus-500"
                  )}
                >
                  <span className="flex items-center gap-2">
                    {node.isRaft ? (
                      <Router className="w-3 h-3" />
                    ) : (
                      <Server className="w-3 h-3" />
                    )}
                    {node.name}
                  </span>
                  <button
                    onClick={() =>
                      setLinkSrc(linkSrc === node.id ? null : node.id)
                    }
                    className="text-xs px-2 py-0.5 bg-dark-700 hover:bg-dark-600 rounded"
                  >
                    {linkSrc === node.id ? 'Selected' : 'Link'}
                  </button>
                </div>
              ))}
            </div>
          </div>
        )}

        {/* Link builder */}
        {nodes.length >= 2 && (
          <div className="mt-4 pt-4 border-t border-dark-800">
            <label className="text-xs text-dark-400 mb-1 block flex items-center gap-2">
              <Link2 className="w-3 h-3" />
              Add Link
            </label>

            <div className="space-y-2">
              <select
                value={linkSrc?.toString() || ''}
                onChange={(e) => setLinkSrc(Number(e.target.value) || null)}
                className="w-full px-3 py-2 bg-dark-900 border border-dark-700 rounded text-sm"
              >
                <option value="">Source node...</option>
                {availableNodes.map(node => (
                  <option key={node.id} value={node.id}>
                    {node.name}
                  </option>
                ))}
              </select>

              <select
                value={linkDst?.toString() || ''}
                onChange={(e) => setLinkDst(Number(e.target.value) || null)}
                className="w-full px-3 py-2 bg-dark-900 border border-dark-700 rounded text-sm"
              >
                <option value="">Destination node...</option>
                {nodes
                  .filter(n => n.id !== linkSrc)
                  .map(node => (
                    <option key={node.id} value={node.id}>
                      {node.name}
                    </option>
                  ))}
              </select>

              <div className="grid grid-cols-2 gap-2">
                <div>
                  <label className="text-xs text-dark-400">Latency (ms)</label>
                  <input
                    type="number"
                    value={linkLatency}
                    onChange={(e) => setLinkLatency(Number(e.target.value))}
                    min={1}
                    max={1000}
                    className="w-full px-3 py-2 bg-dark-900 border border-dark-700 rounded text-sm"
                  />
                </div>
                <div>
                  <label className="text-xs text-dark-400">Bandwidth (Mbps)</label>
                  <input
                    type="number"
                    value={linkBandwidth}
                    onChange={(e) => setLinkBandwidth(Number(e.target.value))}
                    min={1}
                    max={10000}
                    className="w-full px-3 py-2 bg-dark-900 border border-dark-700 rounded text-sm"
                  />
                </div>
              </div>

              <button
                onClick={handleAddLink}
                disabled={!linkSrc || !linkDst}
                className="w-full px-3 py-2 bg-nexus-600 hover:bg-nexus-500 disabled:bg-dark-800 disabled:text-dark-500 rounded-lg text-sm font-medium transition-colors"
              >
                Create Link
              </button>
            </div>
          </div>
        )}

        {/* Active links */}
        {links.length > 0 && (
          <div className="mt-4">
            <label className="text-xs text-dark-400 mb-1 block">
              Active Links ({links.length})
            </label>
            <div className="space-y-1 text-xs text-dark-300">
              {links.map(link => {
                const srcNode = nodes.find(n => n.id === link.src);
                const dstNode = nodes.find(n => n.id === link.dst);
                return (
                  <div key={link.id} className="flex items-center justify-between">
                    <span>
                      {srcNode?.name} → {dstNode?.name}
                    </span>
                    <span className="text-dark-400">
                      {link.latency}ms / {link.bandwidth}Mbps
                    </span>
                  </div>
                );
              })}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
