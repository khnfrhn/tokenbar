import { useEffect, useState } from 'react';
import { useProviders, useUsage, useTheme, useHistory } from './hooks';
import { isTauri } from './types';
import {
  Header,
  SettingsPanel,
  ProviderCard,
  LoadingState,
  ConnectPrompt,
  Footer,
  RefreshButton,
} from './components';

function App() {
  const [showSettings, setShowSettings] = useState(false);
  const { providers, fetchProviders, connectedCount } = useProviders();
  const { usage, loading, refresh } = useUsage();
  const { history, fetchHistory } = useHistory();

  // Initialize theme on app load
  useTheme();

  useEffect(() => {
    fetchProviders();
  }, [fetchProviders]);

  const handleProviderChange = async () => {
    console.log('[TokenBar] handleProviderChange called - refreshing providers...');
    await fetchProviders();
    console.log('[TokenBar] fetchProviders completed');
    await refresh();
    await fetchHistory();
    console.log('[TokenBar] handleProviderChange completed');
  };

  // Settings View
  if (showSettings) {
    return (
      <div className="app">
        <div className="crt-overlay" />
        <SettingsPanel
          providers={providers}
          onClose={() => setShowSettings(false)}
          onProviderChange={handleProviderChange}
        />
      </div>
    );
  }

  // Main View
  return (
    <div className="app">
      <div className="crt-overlay" />
      <div className="app-content">
        <Header
          connectedCount={connectedCount}
          onSettingsClick={() => setShowSettings(true)}
        />

        {loading && !usage ? (
          <LoadingState />
        ) : usage ? (
          <>
            <div className="cards-list">
              {connectedCount === 0 && (
                <ConnectPrompt onClick={() => setShowSettings(true)} />
              )}
              {usage.providers.map(p => (
                <ProviderCard
                  key={p.provider}
                  usage={p}
                  history={history[p.provider]}
                />
              ))}
            </div>

            <Footer lastUpdated={usage.lastUpdated} fromCache={usage.fromCache} />
            <RefreshButton loading={loading} onClick={refresh} />
          </>
        ) : null}

        {!isTauri() && (
          <div style={{ marginTop: 16, textAlign: 'center', fontSize: 9, color: '#5c5c52', letterSpacing: 1 }}>
            SIMULATION MODE
          </div>
        )}
      </div>
    </div>
  );
}

export default App;
