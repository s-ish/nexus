import { useSimulationStore } from '@/store/simulationStore';
import { Activity, Clock, Target, Network, Gauge } from 'lucide-react';
import { useState, useEffect } from 'react';

export function MetricsDashboard() {
  const { isRunning, speed, timestamp, nodes, links } = useSimulationStore();
  const [throughput, setThroughput] = useState(0);
  const [avgLatency, setAvgLatency] = useState(0);
  const [availability, setAvailability] = useState(100);

  // Simulate changing metrics
  useEffect(() => {
    if (!isRunning) return;

    const interval = setInterval(() => {
      // Fake metrics based on network state
      const activeLinks = links.filter(l => l.isUp).length;
      const totalLinks = links.length || 1;
      setAvailability(Math.round((activeLinks / totalLinks) * 100));

      // Randomize throughput
      setThroughput(Math.floor(1000 + Math.random() * 5000));

      // Randomize latency
      setAvgLatency(Math.floor(5 + Math.random() * 50));
    }, 1000);

    return () => clearInterval(interval);
  }, [isRunning, links]);

  const formatUptime = (ms: number) => {
    const seconds = Math.floor(ms / 1000);
    const minutes = Math.floor(seconds / 60);
    const hours = Math.floor(minutes / 60);
    return `${hours.toString().padStart(2, '0')}:${(minutes % 60).toString().padStart(2, '0')}:${(seconds % 60).toString().padStart(2, '0')}`;
  };

  return (
    <div className="glass rounded-xl p-4 space-y-4">
      <h3 className="text-sm font-semibold text-dark-200 flex items-center gap-2">
        <Activity className="w-4 h-4 text-nexus-400" />
        Performance Metrics
      </h3>

      {/* Sim time */}
      <div className="grid grid-cols-2 gap-3">
        <div className="bg-dark-900/50 rounded-lg p-3">
          <div className="flex items-center gap-2 text-xs text-dark-400 mb-1">
            <Clock className="w-3 h-3" />
            Sim Time
          </div>
          <div className="text-xl font-mono text-nexus-300">
            {formatUptime(timestamp)}
          </div>
        </div>

        <div className="bg-dark-900/50 rounded-lg p-3">
          <div className="flex items-center gap-2 text-xs text-dark-400 mb-1">
            <Gauge className="w-3 h-3" />
            Speed
          </div>
          <div className="text-xl font-mono text-nexus-300">
            {speed.toFixed(1)}x
          </div>
        </div>
      </div>

      {/* Key metrics */}
      <div className="space-y-3">
        <MetricCard
          icon={<Target className="w-4 h-4 text-green-400" />}
          label="Throughput"
          value={`${throughput.toLocaleString()} msg/s`}
          trend={throughput > 3000 ? 'up' : 'stable'}
        />

        <MetricCard
          icon={<Network className="w-4 h-4 text-blue-400" />}
          label="Avg Latency"
          value={`${avgLatency} ms`}
          trend={avgLatency < 20 ? 'good' : 'stable'}
        />

        <MetricCard
          icon={<Activity className="w-4 h-4" />}
          label="Availability"
          value={`${availability}%`}
          trend={availability === 100 ? 'up' : 'down'}
        />
      </div>

      {/* Cluster stats */}
      <div className="pt-3 border-t border-dark-800 space-y-2">
        <h4 className="text-xs font-medium text-dark-400 uppercase tracking-wider">
          Cluster
        </h4>
        <div className="grid grid-cols-2 gap-2 text-xs">
          <div className="flex justify-between">
            <span className="text-dark-500">Nodes</span>
            <span className="font-mono">{nodes.length}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-dark-500">Raft Nodes</span>
            <span className="font-mono">
              {nodes.filter(n => n.isRaft).length}
            </span>
          </div>
          <div className="flex justify-between">
            <span className="text-dark-500">Links</span>
            <span className="font-mono">{links.length}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-dark-500">Active</span>
            <span className="font-mono text-green-400">
              {links.filter(l => l.isUp).length}
            </span>
          </div>
        </div>
      </div>

      {/* Real-time log */}
      <div className="pt-3 border-t border-dark-800">
        <h4 className="text-xs font-medium text-dark-400 uppercase tracking-wider mb-2">
          Real-time Events
        </h4>
        <div className="h-32 overflow-y-auto font-mono text-xs space-y-1">
          {isRunning && (
            <div className="text-nexus-400">
              [{new Date().toLocaleTimeString()}] Simulation running...
            </div>
          )}
          {!isRunning && (
            <div className="text-yellow-400">
              [{new Date().toLocaleTimeString()}] Paused
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

interface MetricCardProps {
  icon: React.ReactNode;
  label: string;
  value: string;
  trend: 'up' | 'down' | 'stable' | 'good';
}

function MetricCard({ icon, label, value, trend }: MetricCardProps) {
  const trendColor = {
    up: 'text-green-400',
    down: 'text-red-400',
    stable: 'text-dark-400',
    good: 'text-nexus-400',
  }[trend];

  return (
    <div className="bg-dark-900/50 rounded-lg p-3">
      <div className="flex items-center justify-between mb-1">
        <span className="text-xs text-dark-400 flex items-center gap-1">
          {icon}
          {label}
        </span>
        <span className={`text-xs font-mono ${trendColor}`}>
          {trend === 'up' && '↑'}
          {trend === 'down' && '↓'}
          {trend === 'stable' && '→'}
          {trend === 'good' && '✓'}
        </span>
      </div>
      <div className="text-lg font-bold text-dark-100 font-mono">
        {value}
      </div>
    </div>
  );
}
