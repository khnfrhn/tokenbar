import { useState } from 'react';
import { ProviderInfo, PROVIDER_META, isTauri } from '../types';
import { useCredentials, useSettings, useTheme, Theme } from '../hooks';

interface SettingsPanelProps {
  providers: ProviderInfo[];
  onClose: () => void;
  onProviderChange: () => Promise<void>;
}

export function SettingsPanel({ providers, onClose, onProviderChange }: SettingsPanelProps) {
  const [selectedProvider, setSelectedProvider] = useState<ProviderInfo | null>(null);
  const [apiKey, setApiKey] = useState('');
  const [saveError, setSaveError] = useState<string | null>(null);
  const { saving, saveApiKey, removeApiKey } = useCredentials();
  const { autostart, toggleAutostart } = useSettings();
  const { theme, setTheme } = useTheme();

  const themeLabels: Record<Theme, string> = {
    dark: 'DARK',
    light: 'LIGHT',
    system: 'AUTO',
  };

  const cycleTheme = () => {
    const next: Record<Theme, Theme> = { dark: 'light', light: 'system', system: 'dark' };
    setTheme(next[theme]);
  };

  const handleSaveKey = async () => {
    if (!selectedProvider || !apiKey.trim()) return;

    setSaveError(null);
    try {
      const result = await saveApiKey(selectedProvider.id, apiKey);

      if (result.success) {
        // First refresh providers, then clear form
        await onProviderChange();
        setApiKey('');
        setSelectedProvider(null);
      } else {
        setSaveError(result.error || 'Failed to save API key');
      }
    } catch (e) {
      setSaveError(String(e));
    }
  };

  const handleDisconnect = async (providerId: string) => {
    const result = await removeApiKey(providerId);
    if (result.success) {
      onProviderChange();
    }
  };

  const handleClose = () => {
    setSelectedProvider(null);
    setApiKey('');
    setSaveError(null);
    onClose();
  };

  const handleBack = () => {
    setSelectedProvider(null);
    setApiKey('');
    setSaveError(null);
  };

  return (
    <div className="settings-panel">
      <div className="settings-header">
        <span className="settings-title">SETTINGS</span>
        <button className="header-btn" onClick={handleClose}>✕</button>
      </div>

      {selectedProvider ? (
        <ConnectForm
          provider={selectedProvider}
          apiKey={apiKey}
          saving={saving}
          error={saveError}
          onApiKeyChange={setApiKey}
          onSave={handleSaveKey}
          onBack={handleBack}
        />
      ) : (
        <>
          <ProviderList
            providers={providers}
            onSelect={setSelectedProvider}
            onDisconnect={handleDisconnect}
          />

          {isTauri() && (
            <div className="app-settings">
              <div className="settings-section-title">APP SETTINGS</div>

              <div className="setting-item">
                <div className="setting-info">
                  <div className="setting-name">START WITH WINDOWS</div>
                  <div className="setting-desc">Launch TokenBar when you log in</div>
                </div>
                <button
                  className={`toggle-btn ${autostart ? 'active' : ''}`}
                  onClick={toggleAutostart}
                >
                  {autostart ? 'ON' : 'OFF'}
                </button>
              </div>

              <div className="setting-item">
                <div className="setting-info">
                  <div className="setting-name">GLOBAL SHORTCUT</div>
                  <div className="setting-desc">Ctrl+Shift+T to show/hide</div>
                </div>
                <span className="setting-value">ACTIVE</span>
              </div>

              <div className="setting-item">
                <div className="setting-info">
                  <div className="setting-name">THEME</div>
                  <div className="setting-desc">Visual appearance</div>
                </div>
                <button className="toggle-btn" onClick={cycleTheme}>
                  {themeLabels[theme]}
                </button>
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}

interface ConnectFormProps {
  provider: ProviderInfo;
  apiKey: string;
  saving: boolean;
  error: string | null;
  onApiKeyChange: (key: string) => void;
  onSave: () => void;
  onBack: () => void;
}

function ConnectForm({ provider, apiKey, saving, error, onApiKeyChange, onSave, onBack }: ConnectFormProps) {
  const meta = PROVIDER_META[provider.id];

  return (
    <>
      <button className="back-btn" onClick={onBack}>← BACK</button>
      <div className="connect-form">
        <div className="form-provider">
          <span className="form-provider-icon">{meta?.icon}</span>
          <span className="form-provider-name">{meta?.label}</span>
        </div>
        <label className="form-label">AUTHORIZATION KEY</label>
        <div className="form-hint">Format: <code>{provider.keyHint}</code></div>
        <input
          type="password"
          className="form-input"
          value={apiKey}
          onChange={(e) => onApiKeyChange(e.target.value)}
          placeholder={provider.keyHint}
          onKeyDown={(e) => e.key === 'Enter' && onSave()}
        />
        {error && <div className="form-error">{error}</div>}
        <button
          className="btn-authorize"
          onClick={onSave}
          disabled={saving || !apiKey.trim()}
        >
          {saving ? 'VALIDATING...' : 'AUTHORIZE'}
        </button>
        {provider.consoleUrl && (
          <a href={provider.consoleUrl} target="_blank" rel="noopener noreferrer" className="form-link">
            GET API KEY →
          </a>
        )}
      </div>
    </>
  );
}

interface ProviderListProps {
  providers: ProviderInfo[];
  onSelect: (provider: ProviderInfo) => void;
  onDisconnect: (providerId: string) => void;
}

function ProviderList({ providers, onSelect, onDisconnect }: ProviderListProps) {
  return (
    <div className="provider-list">
      {providers.map(p => {
        const meta = PROVIDER_META[p.id];
        return (
          <div key={p.id} className="provider-item">
            <div className="provider-item-info">
              <span className="provider-item-icon">{meta?.icon}</span>
              <div>
                <div className="provider-item-name">{meta?.label}</div>
                <div className={`provider-item-status ${p.connected ? 'connected' : ''}`}>
                  {p.connected ? '● CONNECTED' : '○ OFFLINE'}
                </div>
              </div>
            </div>
            {p.connected ? (
              <button className="btn-prune" onClick={() => onDisconnect(p.id)}>PRUNE</button>
            ) : (
              <button className="btn-link" onClick={() => onSelect(p)}>LINK</button>
            )}
          </div>
        );
      })}
    </div>
  );
}
