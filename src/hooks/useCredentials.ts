import { useState, useCallback } from 'react';
import { isTauri } from '../types';

interface SaveResult {
  success: boolean;
  error?: string;
}

export function useCredentials() {
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const saveApiKey = useCallback(async (providerId: string, key: string): Promise<SaveResult> => {
    if (!key.trim()) {
      return { success: false, error: 'API key cannot be empty' };
    }

    setSaving(true);
    setError(null);

    try {
      if (isTauri()) {
        const { invoke } = await import('@tauri-apps/api/core');
        console.log('[TokenBar] Saving API key for:', providerId);
        await invoke('save_api_key', { provider: providerId, key: key.trim() });
        console.log('[TokenBar] API key saved successfully');
        return { success: true };
      } else {
        // Simulation mode
        await new Promise(r => setTimeout(r, 1000));
        return { success: true };
      }
    } catch (e) {
      const errorMsg = String(e);
      console.error('[TokenBar] Failed to save API key:', errorMsg);
      setError(errorMsg);
      return { success: false, error: errorMsg };
    } finally {
      setSaving(false);
    }
  }, []);

  const removeApiKey = useCallback(async (providerId: string): Promise<SaveResult> => {
    setSaving(true);
    setError(null);

    try {
      if (isTauri()) {
        const { invoke } = await import('@tauri-apps/api/core');
        await invoke('remove_api_key', { provider: providerId });
        return { success: true };
      } else {
        // Simulation mode
        await new Promise(r => setTimeout(r, 500));
        return { success: true };
      }
    } catch (e) {
      const errorMsg = String(e);
      setError(errorMsg);
      return { success: false, error: errorMsg };
    } finally {
      setSaving(false);
    }
  }, []);

  const clearError = useCallback(() => setError(null), []);

  return {
    saving,
    error,
    saveApiKey,
    removeApiKey,
    clearError,
  };
}
