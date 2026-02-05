interface RefreshButtonProps {
  loading: boolean;
  onClick: () => void;
}

export function RefreshButton({ loading, onClick }: RefreshButtonProps) {
  return (
    <button className="refresh-btn" onClick={onClick} disabled={loading}>
      {loading ? (
        <>
          <span className="spinner" style={{ width: 14, height: 14, marginBottom: 0, borderWidth: 2 }} />
          SYNCING...
        </>
      ) : (
        '↻ REFRESH TIMELINE'
      )}
    </button>
  );
}
