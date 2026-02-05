interface UsageBarProps {
  percent: number;
  className?: string;
}

export function getStatusClass(percent: number): string {
  if (percent >= 90) return 'danger';
  if (percent >= 70) return 'warning';
  return '';
}

export function getStatusLabel(percent: number): string {
  if (percent >= 90) return 'CRITICAL';
  if (percent >= 70) return 'CAUTION';
  return 'ACTIVE';
}

export function UsageBar({ percent, className = '' }: UsageBarProps) {
  const statusClass = getStatusClass(percent);

  return (
    <div className={`progress-bar ${className}`}>
      <div
        className={`progress-fill ${statusClass}`}
        style={{ width: `${Math.min(percent, 100)}%` }}
      />
    </div>
  );
}
