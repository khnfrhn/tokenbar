import { useState, useCallback } from 'react';
import { ProviderInfo, isTauri } from '../types';

const MOCK_PROVIDERS: ProviderInfo[] = [
  { id: 'anthropic', name: 'Anthropic', connected: true, keyHint: 'sk-ant-api...', consoleUrl: 'https://console.anthropic.com' },
  { id: 'openai', name: 'OpenAI', connected: true, keyHint: 'sk-...', consoleUrl: 'https://platform.openai.com/api-keys' },
  { id: 'elevenlabs', name: 'ElevenLabs', connected: true, keyHint: 'API key', consoleUrl: 'https://elevenlabs.io/app/settings/api-keys' },
];

export function useProviders() {
  const [providers, setProviders] = useState<ProviderInfo[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const fetchProviders = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      if (isTauri()) {
        const { invoke } = await import('@tauri-apps/api/core');
        console.log('[TokenBar] Fetching providers...');
        const data = await invoke<ProviderInfo[]>('get_providers');
        console.log('[TokenBar] Providers received:', data);
        setProviders(data);
      } else {
        // Simulation mode
        await new Promise(r => setTimeout(r, 200));
        setProviders(MOCK_PROVIDERS);
      }
    } catch (e) {
      setError(String(e));
      console.error('[TokenBar] Failed to fetch providers:', e);
    } finally {
      setLoading(false);
    }
  }, []);

  const connectedCount = providers.filter(p => p.connected).length;

  return {
    providers,
    loading,
    error,
    fetchProviders,
    connectedCount,
  };
}
