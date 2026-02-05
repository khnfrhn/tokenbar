interface HeaderProps {
  connectedCount: number;
  onSettingsClick: () => void;
}

export function Header({ connectedCount, onSettingsClick }: HeaderProps) {
  return (
    <div className="header">
      <div className="logo">
        <div className="logo-title">⏱ TOKENBAR</div>
        <div className="logo-subtitle">
          {connectedCount} PROVIDER{connectedCount !== 1 ? 'S' : ''} MONITORED
        </div>
      </div>
      <button className="header-btn" onClick={onSettingsClick}>⚙</button>
    </div>
  );
}
