// Shared TypeScript types

export interface UsageMetric {
  label: string;
  used: number;
  limit: number;
  unit: string;
}

export interface ProviderUsage {
  provider: string;
  usage_percent: number;
  usage_label: string;
  usage_detail: string;
  reset_time: string;
  metrics: UsageMetric[];
  connected: boolean;
  error?: string;
}

export interface AllUsageData {
  providers: ProviderUsage[];
  lastUpdated: string;
  fromCache?: boolean;
}

export interface ProviderInfo {
  id: string;
  name: string;
  connected: boolean;
  keyHint: string;
  consoleUrl: string;
}

export interface ProviderMeta {
  icon: string;
  label: string;
  note?: string;
}

export const PROVIDER_META: Record<string, ProviderMeta> = {
  anthropic: { icon: '🧠', label: 'CLAUDE', note: 'Rate limits only (Admin API needed for billing)' },
  openai: { icon: '🤖', label: 'OPENAI', note: 'Billing requires dashboard access' },
  elevenlabs: { icon: '🔊', label: 'ELEVEN' },
  groq: { icon: '⚡', label: 'GROQ', note: 'Ultra-fast inference' },
};

// Type guard for Tauri environment
export function isTauri(): boolean {
  return typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__;
}

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}
