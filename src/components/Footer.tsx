interface FooterProps {
  lastUpdated: string;
  fromCache?: boolean;
}

export function Footer({ lastUpdated, fromCache }: FooterProps) {
  const timeDisplay = lastUpdated.includes('UTC')
    ? lastUpdated
    : new Date(lastUpdated).toLocaleTimeString();

  return (
    <div className="footer">
      <span>
        LAST SYNC: {timeDisplay}
        {fromCache && <span className="cache-indicator"> (CACHED)</span>}
      </span>
      <span className="footer-tagline">FOR ALL TIME. ALWAYS.</span>
    </div>
  );
}
