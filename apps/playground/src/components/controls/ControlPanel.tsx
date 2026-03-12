import { useSimulationStore } from '@/store/simulationStore';
import { Play, Pause, SkipForward, RotateCcw, Settings2 } from 'lucide-react';
import { cn } from '@/lib/utils';

export function ControlPanel() {
  const { isRunning, start, stop, tick, speed, setSpeed } = useSimulationStore();

  const speedPresets = [0.5, 1, 2, 5, 10];

  return (
    <div className="absolute top-20 left-1/2 -translate-x-1/2 z-40 glass rounded-xl p-3 flex items-center gap-4 shadow-2xl">
      {/* Playback controls */}
      <div className="flex items-center gap-1">
        <button
          onClick={() => tick()}
          className="p-2 rounded-lg hover:bg-dark-700 transition-colors"
          title="Step"
        >
          <SkipForward className="w-5 h-5" />
        </button>

        <div className="w-px h-6 bg-dark-700 mx-2" />

        {isRunning ? (
          <button
            onClick={stop}
            className="p-2 rounded-lg hover:bg-red-900/30 text-red-400 transition-colors"
            title="Pause"
          >
            <Pause className="w-5 h-5" />
          </button>
        ) : (
          <button
            onClick={start}
            className="p-2 rounded-lg hover:bg-green-900/30 text-green-400 transition-colors glow"
            title="Start"
          >
            <Play className="w-5 h-5" />
          </button>
        )}
      </div>

      <div className="w-px h-6 bg-dark-700" />

      {/* Speed control */}
      <div className="flex items-center gap-2">
        <span className="text-xs text-dark-400">Speed:</span>
        <div className="flex items-center gap-1">
          {speedPresets.map((preset) => (
            <button
              key={preset}
              onClick={() => setSpeed(preset)}
              className={cn(
                "px-2 py-1 text-xs rounded transition-colors",
                speed === preset
                  ? "bg-nexus-600 text-white"
                  : "hover:bg-dark-700 text-dark-300"
              )}
            >
              {preset}x
            </button>
          ))}
        </div>
      </div>

      <div className="w-px h-6 bg-dark-700" />

      {/* Quick actions */}
      <button
        className="flex items-center gap-2 px-3 py-1.5 text-xs rounded-lg hover:bg-dark-700 transition-colors"
        title="Reset"
      >
        <RotateCcw className="w-4 h-4" />
        Reset
      </button>

      <button
        className="flex items-center gap-2 px-3 py-1.5 text-xs rounded-lg hover:bg-dark-700 transition-colors"
        title="Settings"
      >
        <Settings2 className="w-4 h-4" />
      </button>
    </div>
  );
}
