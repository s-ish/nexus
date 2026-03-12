'use client';

import { Canvas } from '@react-three/fiber';
import { OrbitControls, Sphere, Line } from '@react-three/drei';
import { useSimulationStore } from '@/store/simulationStore';
import { useMemo } from 'react';
import * as THREE from 'three';

export function ThreeDNetworkViewer() {
  const { nodes, links } = useSimulationStore();

  const nodePositions = useMemo(() => {
    const positions = new Map<number, [number, number, number]>();
    nodes.forEach(node => {
      positions.set(node.id, [node.x / 100, node.y / 100, 0]);
    });
    return positions;
  }, [nodes]);

  const linkSegments = useMemo(() => {
    const segments: Array<[number, number, number, number, number, number]> = [];
    links.forEach(link => {
      const src = nodePositions.get(link.src);
      const dst = nodePositions.get(link.dst);
      if (src && dst) {
        segments.push([...src, ...dst]);
      }
    });
    return segments;
  }, [links, nodePositions]);

  return (
    <Canvas camera={{ position: [0, 0, 500], fov: 60 }}>
      <ambientLight intensity={0.4} />
      <pointLight position={[100, 100, 100]} intensity={1} />

      {/* Links */}
      {linkSegments.map(([x1, y1, z1, x2, y2, z2], index) => (
        <Line
          key={index}
          points={[
            new THREE.Vector3(x1, y1, z1),
            new THREE.Vector3(x2, y2, z2),
          ]}
          color="#0ea5e9"
          lineWidth={1 + (links[index]?.utilization || 0) * 3}
          transparent
          opacity={0.6}
        />
      ))}

      {/* Nodes */}
      {nodes.map(node => {
        const [x, y, z] = nodePositions.get(node.id) || [0, 0, 0];
        const isRaft = node.isRaft;
        const radius = isRaft ? 8 : 5;
        const color = isRaft ? '#0ea5e9' : '#6366f1';

        return (
          <group key={node.id} position={[x, y, z]}>
            <Sphere args={[radius, 32, 32]}>
              <meshStandardMaterial
                color={color}
                emissive={color}
                emissiveIntensity={0.3}
                transparent
                opacity={0.9}
              />
            </Sphere>

            {/* Glow for Raft nodes */}
            {isRaft && (
              <Sphere args={[radius + 2, 32, 32]}>
                <meshBasicMaterial
                  color={color}
                  transparent
                  opacity={0.2}
                />
              </Sphere>
            )}
          </group>
        );
      })}

      <OrbitControls autoRotate autoRotateSpeed={0.5} />
    </Canvas>
  );
}
