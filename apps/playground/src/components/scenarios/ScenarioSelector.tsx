'use client';

import { useState } from 'react';
import { Play, Star, Zap, GitBranch } from 'lucide-react';
import { cn } from '@/lib/utils';
import { getAllScenarios, getScenario } from '@/scenarios';

const scenarios = getAllScenarios();

export function ScenarioSelector() {
  const [selectedScenario, setSelectedScenario] = useState<string | null>(null);

  const difficultyColors = {
    beginner: 'bg-green-900/30 text-green-300 border-green-700/50',
    intermediate: 'bg-yellow-900/30 text-yellow-300 border-yellow-700/50',
    advanced: 'bg-red-900/30 text-red-300 border-red-700/50',
  };

  return (
    <div className="glass rounded-xl p-4 space-y-3">
      <h3 className="text-sm font-semibold text-dark-200 flex items-center gap-2">
        <Play className="w-4 h-4 text-nexus-400" />
        Demo Scenarios
      </h3>

      <div className="space-y-2">
        {scenarios.map((scenario) => (
          <div
            key={scenario.id}
            className={cn(
              "p-3 rounded-lg border cursor-pointer transition-all group",
              selectedScenario === scenario.id
                ? "bg-nexus-900/30 border-nexus-700/50"
                : "bg-dark-900/30 border-dark-700/50 hover:border-dark-600"
            )}
            onClick={() => setSelectedScenario(scenario.id)}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="flex-1">
                <div className="flex items-center gap-2 mb-1">
                  {(() => {
                    let icon;
                    switch (scenario.icon) {
                      case '👑': icon = <Star className="w-4 h-4" />; break;
                      case '🔗': icon = <GitBranch className="w-4 h-4" />; break;
                      case '💥': icon = <Zap className="w-4 h-4" />; break;
                      case '⚖️': icon = <Star className="w-4 h-4" />; break;
                      default: icon = <Star className="w-4 h-4" />;
                    }
                    return <span className="text-nexus-400 group-hover:text-nexus-300 transition-colors">{icon}</span>;
                  })()}
                  <span className="font-medium text-sm">{scenario.name}</span>
                </div>
                <p className="text-xs text-dark-400 leading-relaxed">
                  {scenario.description}
                </p>
              </div>
              <span
                className={cn(
                  "px-2 py-0.5 text-[10px] font-medium rounded border",
                  difficultyColors[scenario.difficulty]
                )}
              >
                {scenario.difficulty}
              </span>
            </div>
          </div>
        ))}
      </div>

      {selectedScenario && (
        <button
          onClick={() => {
            const scenario = getScenario(selectedScenario);
            if (scenario) {
              scenario.setup();
            }
          }}
          className="w-full px-4 py-2 bg-gradient-to-r from-nexus-600 to-nexus-400 hover:from-nexus-500 hover:to-nexus-300 text-white rounded-lg text-sm font-medium transition-all glow"
        >
          Launch Scenario
        </button>
      )}
    </div>
  );
}
