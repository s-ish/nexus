import { useSimulationStore } from '@/store/simulationStore';
import { Server, Crown, Vote, Clock } from 'lucide-react';
import { cn } from '@/lib/utils';

export function RaftVisualization() {
  const { raftStates } = useSimulationStore();

  if (raftStates.length === 0) {
    return (
      <div className="glass rounded-xl p-4">
        <h3 className="text-sm font-semibold text-dark-200 mb-3 flex items-center gap-2">
          <Server className="w-4 h-4 text-nexus-400" />
          Raft Cluster
        </h3>
        <p className="text-xs text-dark-500 italic">
          Add Raft nodes to see consensus state
        </p>
      </div>
    );
  }

  // Find leader
  const leader = raftStates.find(s => s.role === 'Leader');
  const followers = raftStates.filter(s => s.role === 'Follower');
  const candidates = raftStates.filter(s => s.role === 'Candidate');

  const getRoleIcon = (role: string) => {
    switch (role) {
      case 'Leader':
        return <Crown className="w-4 h-4 text-yellow-400" />;
      case 'Candidate':
        return <Vote className="w-4 h-4 text-orange-400" />;
      default:
        return <Server className="w-4 h-4 text-dark-400" />;
    }
  };

  const getRoleColor = (role: string) => {
    switch (role) {
      case 'Leader':
        return 'bg-yellow-900/30 border-yellow-700/50 text-yellow-200';
      case 'Candidate':
        return 'bg-orange-900/30 border-orange-700/50 text-orange-200';
      default:
        return 'bg-dark-800 border-dark-600 text-dark-200';
    }
  };

  return (
    <div className="glass rounded-xl p-4 space-y-4">
      <div className="flex items-center justify-between">
        <h3 className="text-sm font-semibold text-dark-200 flex items-center gap-2">
          <Server className="w-4 h-4 text-nexus-400" />
          Raft Cluster
        </h3>
        <div className="flex items-center gap-2 text-xs">
          <Clock className="w-3 h-3 text-dark-400" />
          <span className="text-dark-400">Term {raftStates[0]?.term || 0}</span>
        </div>
      </div>

      {/* Leader indicator */}
      {leader && (
        <div className="px-3 py-2 bg-yellow-900/20 border border-yellow-700/40 rounded-lg">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Crown className="w-4 h-4 text-yellow-400 animate-pulse" />
              <span className="text-sm font-medium text-yellow-200">
                Leader: Node {leader.nodeId}
              </span>
            </div>
            <span className="text-xs text-yellow-300/70">
              Log: {leader.logLength} entries
            </span>
          </div>
        </div>
      )}

      {/* Node grid */}
      <div className="grid grid-cols-2 gap-2">
        {raftStates.map(node => (
          <div
            key={node.nodeId}
            className={cn(
              "px-3 py-2 rounded-lg border text-xs transition-all",
              getRoleColor(node.role)
            )}
          >
            <div className="flex items-center justify-between mb-1">
              <span className="font-medium">Node {node.nodeId}</span>
              {getRoleIcon(node.role)}
            </div>
            <div className="text-[10px] space-y-0.5 opacity-70">
              <div className="flex justify-between">
                <span>Role</span>
                <span>{node.role}</span>
              </div>
              <div className="flex justify-between">
                <span>Log</span>
                <span>{node.logLength}</span>
              </div>
              {leader && node.role === 'Follower' && (
                <div className="flex justify-between">
                  <span>Follows</span>
                  <span>Node {leader.nodeId}</span>
                </div>
              )}
            </div>
          </div>
        ))}
      </div>

      {/* Status summary */}
      <div className="pt-3 border-t border-dark-800 text-xs text-dark-400 space-y-1">
        <div className="flex items-center justify-between">
          <span className="flex items-center gap-2">
            <div className="w-2 h-2 rounded-full bg-yellow-500" />
            Leaders
          </span>
          <span className="font-mono">{leader ? 1 : 0}</span>
        </div>
        <div className="flex items-center justify-between">
          <span className="flex items-center gap-2">
            <div className="w-2 h-2 rounded-full bg-dark-400" />
            Followers
          </span>
          <span className="font-mono">{followers.length}</span>
        </div>
        <div className="flex items-center justify-between">
          <span className="flex items-center gap-2">
            <div className="w-2 h-2 rounded-full bg-orange-500" />
            Candidates
          </span>
          <span className="font-mono">{candidates.length}</span>
        </div>
      </div>
    </div>
  );
}
