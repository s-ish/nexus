import { Github, ExternalLink, Zap, Cpu } from 'lucide-react';

export function Header() {
  return (
    <header className="h-16 border-b border-dark-800 glass sticky top-0 z-50">
      <div className="flex items-center justify-between h-full px-6">
        <div className="flex items-center gap-3">
          <div className="relative">
            <Cpu className="w-8 h-8 text-nexus-400" />
            <Zap className="w-4 h-4 text-nexus-300 absolute -top-1 -right-1" />
          </div>
          <div>
            <h1 className="text-xl font-bold tracking-tight gradient-text">
              Nexus
            </h1>
            <p className="text-xs text-dark-400">Distributed Systems Playground</p>
          </div>
        </div>

        <nav className="flex items-center gap-6">
          <a
            href="#features"
            className="text-sm text-dark-300 hover:text-nexus-400 transition-colors"
          >
            Features
          </a>
          <a
            href="#scenarios"
            className="text-sm text-dark-300 hover:text-nexus-400 transition-colors"
          >
            Scenarios
          </a>
          <a
            href="https://github.com/yourusername/nexus"
            target="_blank"
            rel="noopener noreferrer"
            className="flex items-center gap-2 px-4 py-2 text-sm bg-dark-800 hover:bg-dark-700 rounded-lg transition-colors"
          >
            <Github className="w-4 h-4" />
            Code
          </a>
          <a
            href="#demo"
            className="flex items-center gap-2 px-4 py-2 text-sm bg-gradient-to-r from-nexus-600 to-nexus-400 hover:from-nexus-500 hover:to-nexus-300 text-white rounded-lg transition-all glow"
          >
            Launch Demo
            <ExternalLink className="w-4 h-4" />
          </a>
        </nav>
      </div>
    </header>
  );
}
