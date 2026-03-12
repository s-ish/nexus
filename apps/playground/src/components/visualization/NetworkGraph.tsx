'use client';

import { useEffect, useRef, useState } from 'react';
import * as d3 from 'd3';
import { useSimulationStore } from '@/store/simulationStore';

export function NetworkGraph() {
  const svgRef = useRef<SVGSVGElement>(null);
  const { nodes, links } = useSimulationStore();
  const [dimensions, setDimensions] = useState({ width: 800, height: 600 });

  useEffect(() => {
    const updateSize = () => {
      if (svgRef.current?.parentElement) {
        const { width, height } = svgRef.current.parentElement.getBoundingClientRect();
        setDimensions({ width, height });
      }
    };

    updateSize();
    window.addEventListener('resize', updateSize);
    return () => window.removeEventListener('resize', updateSize);
  }, []);

  useEffect(() => {
    if (!svgRef.current) return;

    const svg = d3.select(svgRef.current);
    svg.selectAll('*').remove();

    const { width, height } = dimensions;
    const centerX = width / 2;
    const centerY = height / 2;

    // Background gradient
    const defs = svg.append('defs');
    const gradient = defs
      .append('radialGradient')
      .attr('id', 'bg-gradient')
      .attr('cx', '50%')
      .attr('cy', '50%')
      .attr('r', '50%');

    gradient
      .append('stop')
      .attr('offset', '0%')
      .attr('stop-color', '#0c4a6e')
      .attr('stop-opacity', 0.3);

    gradient
      .append('stop')
      .attr('offset', '100%')
      .attr('stop-color', '#082f49')
      .attr('stop-opacity', 0);

    svg
      .append('rect')
      .attr('width', width)
      .attr('height', height)
      .attr('fill', 'url(#bg-gradient)');

    // Convert links to D3 format (source/target as node refs)
    const linkData = links.map(l => ({
      ...l,
      source: nodes.find(n => n.id === l.src),
      target: nodes.find(n => n.id === l.dst),
    }));

    // Create force simulation
    const simulation = d3
      .forceSimulation(nodes as any)
      .force(
        'link',
        d3
          .forceLink(linkData as any)
          .id((d: any) => d.id as number)
          .distance(80)
      )
      .force('charge', d3.forceManyBody().strength(-200))
      .force('center', d3.forceCenter(centerX, centerY))
      .force('collision', d3.forceCollide().radius(25));

    // Draw links
    const link = svg
      .append('g')
      .attr('class', 'links')
      .selectAll('line')
      .data(linkData as any)
      .join('line')
      .attr('stroke', '#0ea5e9')
      .attr('stroke-opacity', 0.6)
      .attr('stroke-width', 2);

    // Draw link utilization gradient
    link.each(function(d: any) {
      if (d.utilization > 0.7) {
        d3.select(this).attr('stroke', '#ef4444').attr('stroke-width', 3);
      } else if (d.utilization > 0.4) {
        d3.select(this).attr('stroke', '#f59e0b').attr('stroke-width', 2.5);
      }
    });

    // Node groups
    const node = svg
      .append('g')
      .attr('class', 'nodes')
      .selectAll('g')
      .data(nodes)
      .join('g')
      .attr('cursor', 'pointer');

    // Node circles
    node
      .append('circle')
      .attr('r', d => d.isRaft ? 20 : 15)
      .attr('fill', d => d.isRaft ? '#0ea5e9' : '#6366f1')
      .attr('stroke', '#fff')
      .attr('stroke-width', 2);

    // Glow effect for Raft nodes
    node
      .filter((d: any) => d.isRaft)
      .append('circle')
      .attr('r', 24)
      .attr('fill', 'none')
      .attr('stroke', '#0ea5e9')
      .attr('stroke-width', 2)
      .attr('stroke-opacity', 0.5)
      .attr('class', 'glow-ring');

    // Node labels
    node
      .append('text')
      .text((d: any) => d.name)
      .attr('text-anchor', 'middle')
      .attr('dy', -25)
      .attr('fill', '#e5e7eb')
      .attr('font-size', 11)
      .attr('font-weight', 500);

    // Role indicators
    node
      .filter((d: any) => d.role)
      .append('text')
      .text((d: any) => {
        switch (d.role) {
          case 'Leader': return '👑';
          case 'Candidate': return '🗳️';
          default: return '';
        }
      })
      .attr('text-anchor', 'middle')
      .attr('dy', 5)
      .attr('font-size', 12);

    // Drag behavior
    const drag = d3.drag<SVGGElement, any>()
      .on('start', (event: any, d: any) => {
        if (!event.active) simulation.alphaTarget(0.3).restart();
        d.fx = d.x;
        d.fy = d.y;
      })
      .on('drag', (event: any, d: any) => {
        d.fx = event.x;
        d.fy = event.y;
      })
      .on('end', (event: any, d: any) => {
        if (!event.active) simulation.alphaTarget(0);
        d.fx = null;
        d.fy = null;
      });

    node.call(drag as any);

    // Update positions on tick
    simulation.on('tick', () => {
      link
        .attr('x1', (d: any) => d.source.x)
        .attr('y1', (d: any) => d.source.y)
        .attr('x2', (d: any) => d.target.x)
        .attr('y2', (d: any) => d.target.y);

      node.attr('transform', (d: any) => `translate(${d.x}, ${d.y})`);
    });

    return () => {
      simulation.stop();
    };
  }, [nodes, links, dimensions]);

  return (
    <div className="relative w-full h-full">
      <svg
        ref={svgRef}
        width={dimensions.width}
        height={dimensions.height}
        className="w-full h-full"
      />
      <div className="absolute bottom-4 left-4 text-xs text-dark-400 space-y-1">
        <div className="flex items-center gap-2">
          <div className="w-3 h-3 rounded-full bg-nexus-500"></div>
          <span>Raft Node</span>
        </div>
        <div className="flex items-center gap-2">
          <div className="w-3 h-3 rounded-full bg-indigo-500"></div>
          <span>Regular Host</span>
        </div>
        <div className="flex items-center gap-2">
          <div className="w-8 h-1 bg-nexus-400"></div>
          <span>Network Link</span>
        </div>
      </div>
    </div>
  );
}
