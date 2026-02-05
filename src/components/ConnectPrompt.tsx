interface ConnectPromptProps {
  onClick: () => void;
}

export function ConnectPrompt({ onClick }: ConnectPromptProps) {
  return (
    <div className="connect-prompt" onClick={onClick}>
      <div className="connect-icon">🔗</div>
      <div className="connect-title">NO PROVIDERS LINKED</div>
      <div className="connect-subtitle">CLICK TO ESTABLISH CONNECTION</div>
    </div>
  );
}
