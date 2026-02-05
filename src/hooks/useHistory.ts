import { useState, useCallback, useEffect } from 'react';
import { isTauri } from '../types';

export interface HistoryEntry {
  timestamp: number;
  date: string;
  usage_percent: number;
  details: string;
}

export type HistoryData = Record<string, HistoryEntry[]>;

export function useHistory() {
  const [history, setHistory] = useState<HistoryData>({});
  const [loading, setLoading] = useState(false);

  const fetchHistory = useCallback(async () => {
    if (!isTauri()) {
      // Mock data for simulation mode
      const mockData: HistoryData = {
        anthropic: [
          { timestamp: Date.now() - 86400000 * 6, date: '2024-01-22', usage_percent: 25, details: '' },
          { timestamp: Date.now() - 86400000 * 5, date: '2024-01-23', usage_percent: 32, details: '' },
          { timestamp: Date.now() - 86400000 * 4, date: '2024-01-24', usage_percent: 45, details: '' },
          { timestamp: Date.now() - 86400000 * 3, date: '2024-01-25', usage_percent: 38, details: '' },
          { timestamp: Date.now() - 86400000 * 2, date: '2024-01-26', usage_percent: 52, details: '' },
          { timestamp: Date.now() - 86400000, date: '2024-01-27', usage_percent: 45, details: '' },
          { timestamp: Date.now(), date: '2024-01-28', usage_percent: 48, details: '' },
        ],
        openai: [
          { timestamp: Date.now() - 86400000 * 6, date: '2024-01-22', usage_percent: 60, details: '' },
          { timestamp: Date.now() - 86400000 * 5, date: '2024-01-23', usage_percent: 65, details: '' },
          { timestamp: Date.now() - 86400000 * 4, date: '2024-01-24', usage_percent: 58, details: '' },
          { timestamp: Date.now() - 86400000 * 3, date: '2024-01-25', usage_percent: 72, details: '' },
          { timestamp: Date.now() - 86400000 * 2, date: '2024-01-26', usage_percent: 68, details: '' },
          { timestamp: Date.now() - 86400000, date: '2024-01-27', usage_percent: 75, details: '' },
          { timestamp: Date.now(), date: '2024-01-28', usage_percent: 73, details: '' },
        ],
      };
      setHistory(mockData);
      return;
    }

    setLoading(true);
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const data = await invoke<HistoryData>('get_usage_history');
      setHistory(data);
    } catch (e) {
      console.error('Failed to fetch history:', e);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchHistory();
  }, [fetchHistory]);

  return {
    history,
    loading,
    fetchHistory,
  };
}
