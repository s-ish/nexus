interface LoadingStateProps {
  message?: string;
}

export function LoadingState({ message = 'Loading simulation...' }: LoadingStateProps) {
  return (
    <div className="flex items-center justify-center h-full">
      <div className="text-center space-y-4">
        <div className="relative w-16 h-16 mx-auto">
          <div className="absolute inset-0 border-4 border-nexus-900/30 rounded-full" />
          <div className="absolute inset-0 border-4 border-nexus-500 rounded-full border-t-transparent animate-spin" />
        </div>
        <p className="text-dark-400 text-sm">{message}</p>
      </div>
    </div>
  );
}
