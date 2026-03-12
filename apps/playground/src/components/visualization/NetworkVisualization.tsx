'use client';

import { NetworkGraph } from './NetworkGraph';
import { Layers3, Network } from 'lucide-react';
import { useState } from 'react';

export function NetworkVisualization() {
  const [viewMode, setViewMode] = useState<'2d' | '3d'>('2d');

  return (
    <div className="absolute inset-0 pt-16">
      {/* Toolbar */}
      <div className="absolute top-20 right-6 z-30 flex gap-2">
        <button
          onClick={() => setViewMode('2d')}
          className={`glass px-3 py-2 rounded-lg flex items-center gap-2 text-sm transition-all ${
            viewMode === '2d'
              ? 'bg-nexus-600/30 border-nexus-500 text-nexus-200'
              : 'text-dark-400 hover:text-dark-200'
          }`}
        >
          <Network className="w-4 h-4" />
          2D
        </button>
        <button
          onClick={() => setViewMode('3d')}
          className={`glass px-3 py-2 rounded-lg flex items-center gap-2 text-sm transition-all ${
            viewMode === '3d'
              ? 'bg-nexus-600/30 border-nexus-500 text-nexus-200'
              : 'text-dark-400 hover:text-dark-200'
          }`}
        >
          <Layers3 className="w-4 h-4" />
          3D
        </button>
      </div>

      {/* View */}
      <div className="w-full h-full">
        {viewMode === '2d' ? (
          <NetworkGraph />
        ) : (
          <div className="w-full h-full flex items-center justify-center">
            <div className="text-center space-y-4">
              <Layers3 className="w-16 h-16 mx-auto text-nexus-500/30" />
              <p className="text-dark-400">
                3D visualization coming soon
              </p>
              <p className="text-sm text-dark-600">
                Uses Three.js for immersive network exploration
              </p>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
