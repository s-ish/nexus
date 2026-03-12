'use client';

// import { useState } from 'react'; // Unused currently
import { GitBranch, Clock, Network } from 'lucide-react';

interface Span {
  id: string;
  service: string;
  operation: string;
  startTime: number;
  duration: number;
  parentId?: string;
  tags: Array<{ key: string; value: string }>;
}

// Mock trace data
const mockTraces: Span[] = [
  {
    id: '1',
    service: 'frontend',
    operation: 'GET /api/users',
    startTime: 0,
    duration: 45,
    tags: [{ key: 'http.status_code', value: '200' }],
  },
  {
    id: '1.1',
    service: 'frontend',
    operation: 'database.query',
    startTime: 5,
    duration: 30,
    parentId: '1',
    tags: [{ key: 'db.system', value: 'postgresql' }],
  },
  {
    id: '1.2',
    service: 'frontend',
    operation: 'cache.get',
    startTime: 8,
    duration: 12,
    parentId: '1',
    tags: [{ key: 'cache.hit', value: 'true' }],
  },
  {
    id: '2',
    service: 'frontend',
    operation: 'POST /api/orders',
    startTime: 50,
    duration: 120,
    tags: [{ key: 'http.status_code', value: '500' }],
  },
  {
    id: '2.1',
    service: 'backend',
    operation: 'process_order',
    startTime: 55,
    duration: 65,
    parentId: '2',
    tags: [],
  },
  {
    id: '2.1.1',
    service: 'database',
    operation: 'BEGIN TRANSACTION',
    startTime: 56,
    duration: 2,
    parentId: '2.1',
    tags: [],
  },
];

export function TraceViewer() {
  // Future: Allow selecting traces for detailed view
  // const [selectedTrace, setSelectedTrace] = useState<string | null>(null);

  const traceGroups = mockTraces.reduce((acc, span) => {
    const traceId = span.id.split('.')[0];
    if (!acc[traceId]) {
      acc[traceId] = [];
    }
    acc[traceId].push(span);
    return acc;
  }, {} as Record<string, Span[]>);

  const maxDuration = Math.max(...mockTraces.map(t => t.duration));

  const getColorForService = (service: string) => {
    const colors: Record<string, string> = {
      frontend: '#0ea5e9',
      backend: '#6366f1',
      database: '#10b981',
    };
    return colors[service] || '#6b7280';
  };

  return (
    <div className="glass rounded-xl p-4">
      <h3 className="text-sm font-semibold text-dark-200 flex items-center gap-2 mb-3">
        <GitBranch className="w-4 h-4 text-nexus-400" />
        Distributed Traces
      </h3>

      <div className="space-y-2">
        {Object.entries(traceGroups).map(([traceId, spans]) => (
          <div
            key={traceId}
            className="bg-dark-900/50 rounded-lg p-3 border border-dark-700"
          >
            <div className="flex items-center justify-between mb-2">
              <div className="flex items-center gap-2">
                <span className="text-xs font-mono text-dark-400">
                  Trace {traceId}
                </span>
                <span className="text-xs text-dark-500">
                  {spans.length} spans
                </span>
              </div>
              <span className="text-xs text-dark-400">
                {spans.reduce((sum, s) => sum + s.duration, 0)}ms total
              </span>
            </div>

            {/* Timeline */}
            <div className="relative">
              {/* Time axis */}
              <div className="flex items-center text-[10px] text-dark-500 mb-1">
                <Clock className="w-3 h-3 mr-1" />
                <span>Timeline (ms)</span>
              </div>

              <div className="relative h-12">
                {/* Grid lines */}
                {[0, 25, 50, 75, 100].map(pct => (
                  <div
                    key={pct}
                    className="absolute top-0 bottom-0 border-l border-dark-800"
                    style={{ left: `${pct}%` }}
                  />
                ))}

                {/* Spans */}
                {spans
                  .sort((a, b) => a.startTime - b.startTime)
                  .map(span => {
                    const left = (span.startTime / maxDuration) * 100;
                    const width = Math.max((span.duration / maxDuration) * 100, 2);

                    return (
                      <div
                        key={span.id}
                        className="absolute top-1 h-8 rounded flex items-center px-1 text-[10px] text-white truncate cursor-pointer hover:z-10"
                        style={{
                          left: `${left}%`,
                          width: `${width}%`,
                          backgroundColor: getColorForService(span.service),
                        }}
                        title={`${span.service}: ${span.operation} (${span.duration}ms)`}
                      >
                        <Network className="w-2 h-2 mr-1 opacity-70" />
                        {width > 15 && (
                          <span className="truncate">{span.operation}</span>
                        )}
                      </div>
                    );
                  })}
              </div>
            </div>

            {/* Legend */}
            <div className="flex items-center gap-3 mt-2 text-xs">
              {spans.map(span => (
                <div key={span.id} className="flex items-center gap-1">
                  <div
                    className="w-2 h-2 rounded-full"
                    style={{ backgroundColor: getColorForService(span.service) }}
                  />
                  <span className="text-dark-400">{span.service}</span>
                </div>
              ))}
            </div>
          </div>
        ))}

        {mockTraces.length === 0 && (
          <div className="text-center py-8 text-dark-500 text-sm">
            <GitBranch className="w-8 h-8 mx-auto mb-2 opacity-50" />
            No traces captured yet
            <p className="text-xs mt-1">
              Enable distributed tracing to see request flows
            </p>
          </div>
        )}
      </div>
    </div>
  );
}
