//! Usage history storage for tracking trends

use crate::providers::{Provider, ProviderUsage};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const HISTORY_FILE: &str = "usage_history.json";
const MAX_DAYS: usize = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub timestamp: i64,
    pub date: String,
    pub usage_percent: f64,
    pub details: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct UsageHistory {
    pub providers: HashMap<String, Vec<HistoryEntry>>,
}

fn get_history_path() -> Option<PathBuf> {
    std::env::var("APPDATA")
        .ok()
        .map(|app_data| PathBuf::from(app_data).join("TokenBar").join(HISTORY_FILE))
}

fn ensure_dir() -> Result<()> {
    if let Some(path) = get_history_path() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

pub fn load_history() -> UsageHistory {
    let path = match get_history_path() {
        Some(p) if p.exists() => p,
        _ => return UsageHistory::default(),
    };

    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => UsageHistory::default(),
    }
}

pub fn save_history(history: &UsageHistory) -> Result<()> {
    ensure_dir()?;
    let path = get_history_path().ok_or_else(|| anyhow::anyhow!("Could not determine history path"))?;
    let content = serde_json::to_string_pretty(history)?;
    fs::write(path, content)?;
    Ok(())
}

/// Record current usage for all connected providers
pub fn record_usage(usages: &[ProviderUsage]) {
    let mut history = load_history();
    let now = chrono::Utc::now();
    let today = now.format("%Y-%m-%d").to_string();

    for usage in usages {
        if !usage.connected || usage.error.is_some() {
            continue;
        }

        let key = provider_key(usage.provider);
        let entries = history.providers.entry(key.to_string()).or_insert_with(Vec::new);

        // Check if we already have an entry for today
        if let Some(last) = entries.last() {
            if last.date == today {
                // Update today's entry with latest value
                if let Some(entry) = entries.last_mut() {
                    entry.usage_percent = usage.usage_percent;
                    entry.details = usage.usage_detail.clone();
                    entry.timestamp = now.timestamp();
                }
                continue;
            }
        }

        // Add new entry for today
        entries.push(HistoryEntry {
            timestamp: now.timestamp(),
            date: today.clone(),
            usage_percent: usage.usage_percent,
            details: usage.usage_detail.clone(),
        });

        // Trim to max days
        if entries.len() > MAX_DAYS {
            entries.drain(0..entries.len() - MAX_DAYS);
        }
    }

    if let Err(e) = save_history(&history) {
        log::warn!("Failed to save history: {}", e);
    }
}

/// Get history for a specific provider
pub fn get_provider_history(provider: Provider) -> Vec<HistoryEntry> {
    let history = load_history();
    let key = provider_key(provider);
    history.providers.get(key).cloned().unwrap_or_default()
}

/// Get history for all providers (for UI)
pub fn get_all_history() -> HashMap<String, Vec<HistoryEntry>> {
    load_history().providers
}

fn provider_key(provider: Provider) -> &'static str {
    match provider {
        Provider::Anthropic => "anthropic",
        Provider::OpenAI => "openai",
        Provider::ElevenLabs => "elevenlabs",
        Provider::Groq => "groq",
    }
}
