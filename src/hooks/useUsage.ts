import { useState, useCallback, useEffect, useRef } from 'react';
import { AllUsageData, isTauri } from '../types';

const MOCK_USAGE: AllUsageData = {
  providers: [
    { provider: 'anthropic', usage_percent: 45, usage_label: 'Tokens', usage_detail: 'IN: 450K / 1M · OUT: 120K / 500K', reset_time: '5m 30s', metrics: [], connected: true },
    { provider: 'openai', usage_percent: 73, usage_label: 'Tokens', usage_detail: '73K / 100K TPM', reset_time: '1m', metrics: [], connected: true },
    { provider: 'elevenlabs', usage_percent: 12, usage_label: 'Characters', usage_detail: '12K / 100K chars · Creator', reset_time: 'Feb 1', metrics: [], connected: true },
  ],
  lastUpdated: new Date().toISOString(),
};

const REFRESH_INTERVAL = 5 * 60 * 1000; // 5 minutes

export function useUsage(autoRefresh = true) {
  const [usage, setUsage] = useState<AllUsageData | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const intervalRef = useRef<NodeJS.Timeout | null>(null);

  const fetchUsage = useCallback(async (force = false) => {
    setLoading(true);
    setError(null);
    try {
      if (isTauri()) {
        const { invoke } = await import('@tauri-apps/api/core');
        const data = await invoke<AllUsageData>(force ? 'force_refresh' : 'get_usage');
        setUsage(data);
      } else {
        // Simulation mode
        await new Promise(r => setTimeout(r, 500));
        setUsage({ ...MOCK_USAGE, lastUpdated: new Date().toISOString() });
      }
    } catch (e) {
      setError(String(e));
      console.error('Failed to fetch usage:', e);
    } finally {
      setLoading(false);
    }
  }, []);

  const refresh = useCallback(() => fetchUsage(true), [fetchUsage]);

  useEffect(() => {
    fetchUsage();

    if (autoRefresh) {
      intervalRef.current = setInterval(() => fetchUsage(), REFRESH_INTERVAL);
    }

    return () => {
      if (intervalRef.current) {
        clearInterval(intervalRef.current);
      }
    };
  }, [fetchUsage, autoRefresh]);

  return {
    usage,
    loading,
    error,
    refresh,
    fetchUsage,
  };
}
