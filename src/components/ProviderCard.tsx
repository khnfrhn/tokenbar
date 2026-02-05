import { ProviderUsage, PROVIDER_META } from '../types';
import { UsageBar, getStatusClass, getStatusLabel } from './UsageBar';
import { Sparkline } from './Sparkline';
import { HistoryEntry } from '../hooks';

interface ProviderCardProps {
  usage: ProviderUsage;
  history?: HistoryEntry[];
}

export function ProviderCard({ usage, history }: ProviderCardProps) {
  const meta = PROVIDER_META[usage.provider] || { icon: '📊', label: usage.provider.toUpperCase() };

  // Disconnected state
  if (!usage.connected) {
    return (
      <div className="provider-card disconnected">
        <div className="card-header">
          <div className="card-info">
            <span className="card-icon">{meta.icon}</span>
            <span className="card-title">{meta.label}</span>
          </div>
          <div className="card-status">
            <span className="status-dot" style={{ background: '#5c5c52', boxShadow: 'none' }} />
            OFFLINE
          </div>
        </div>
      </div>
    );
  }

  // Error state
  if (usage.error) {
    return (
      <div className="provider-card error">
        <div className="card-header">
          <div className="card-info">
            <span className="card-icon">{meta.icon}</span>
            <span className="card-title">{meta.label}</span>
          </div>
          <div className="card-status error">
            <span className="status-dot error" />
            ERROR
          </div>
        </div>
        <div className="card-detail" style={{ color: '#fca5a5' }}>{usage.error}</div>
      </div>
    );
  }

  // Active state
  const statusClass = getStatusClass(usage.usage_percent);
  const statusLabel = getStatusLabel(usage.usage_percent);

  // Prepare history data for sparkline (last 7 days)
  const historyData = history?.slice(-7).map(h => h.usage_percent) || [];

  return (
    <div className="provider-card">
      <div className="card-header">
        <div className="card-info">
          <span className="card-icon">{meta.icon}</span>
          <span className="card-title">{meta.label}</span>
        </div>
        <div className={`card-status ${statusClass || 'active'}`}>
          <span className={`status-dot ${statusClass}`} />
          {statusLabel}
        </div>
      </div>

      <div className="card-main">
        <div className="card-usage">
          <span className="usage-percent">{usage.usage_percent.toFixed(0)}%</span>
          <span className="usage-label">USED</span>
        </div>

        {historyData.length > 1 && (
          <div className="card-sparkline">
            <Sparkline
              data={historyData}
              width={80}
              height={32}
              color={statusClass === 'danger' ? '#ef4444' : statusClass === 'warning' ? '#f59e0b' : 'var(--accent-primary)'}
            />
            <span className="sparkline-label">7 DAYS</span>
          </div>
        )}
      </div>

      <UsageBar percent={usage.usage_percent} />

      <div className="card-detail">{usage.usage_detail}</div>

      {usage.reset_time && (
        <div className="card-reset">
          <span>⏱</span>
          <span>RESET: {usage.reset_time}</span>
        </div>
      )}
    </div>
  );
}
