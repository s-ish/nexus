import { Header } from '@/components/layout/Header';
import { ControlPanel } from '@/components/controls/ControlPanel';
import { TopologyBuilder } from '@/components/topology/TopologyBuilder';
import { MetricsDashboard } from '@/components/dashboard/MetricsDashboard';
import { RaftVisualization } from '@/components/raft/RaftVisualization';
import { ScenarioSelector } from '@/components/scenarios/ScenarioSelector';
import { NetworkVisualization } from '@/components/visualization/NetworkVisualization';
import { TraceViewer } from '@/components/panel/TraceViewer';
import { useSimulationStore } from '@/store/simulationStore';
import { useEffect } from 'react';

function App() {
  const { initialized, initSimulation } = useSimulationStore();

  useEffect(() => {
    if (!initialized) {
      initSimulation();
    }
  }, [initialized, initSimulation]);

  return (
    <div className="h-screen w-screen bg-dark-950 text-dark-100 overflow-hidden">
      <div className="flex flex-col h-full">
        <Header />

        <div className="flex flex-1 overflow-hidden">
          {/* Left sidebar */}
          <aside className="w-80 border-r border-dark-800 overflow-y-auto glass">
            <div className="p-4 space-y-4">
              <TopologyBuilder />
              <ScenarioSelector />
            </div>
          </aside>

          {/* Main view */}
          <main className="flex-1 relative">
            <ControlPanel />
            <NetworkVisualization />
          </main>

          {/* Right sidebar */}
          <aside className="w-96 border-l border-dark-800 p-4 overflow-y-auto space-y-4">
            <RaftVisualization />
            <MetricsDashboard />
            <TraceViewer />
          </aside>
        </div>
      </div>

      {/* <Toaster /> TODO: Add toast notifications */}
    </div>
  );
}

export default App;
