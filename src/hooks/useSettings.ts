import { useState, useCallback, useEffect } from 'react';
import { isTauri } from '../types';

export function useSettings() {
  const [autostart, setAutostart] = useState(false);
  const [loading, setLoading] = useState(true);

  const fetchAutostart = useCallback(async () => {
    if (!isTauri()) {
      setLoading(false);
      return;
    }

    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const enabled = await invoke<boolean>('get_autostart_enabled');
      setAutostart(enabled);
    } catch (e) {
      console.error('Failed to get autostart status:', e);
    } finally {
      setLoading(false);
    }
  }, []);

  const toggleAutostart = useCallback(async () => {
    if (!isTauri()) return;

    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const newValue = !autostart;
      await invoke('set_autostart_enabled', { enabled: newValue });
      setAutostart(newValue);
    } catch (e) {
      console.error('Failed to toggle autostart:', e);
    }
  }, [autostart]);

  useEffect(() => {
    fetchAutostart();
  }, [fetchAutostart]);

  return {
    autostart,
    loading,
    toggleAutostart,
  };
}
