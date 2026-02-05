//! Persistent cache for usage data

use crate::providers::{Provider, ProviderUsage};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const CACHE_FILE: &str = "usage_cache.json";
const CACHE_MAX_AGE_SECS: i64 = 300; // 5 minutes

#[derive(Debug, Serialize, Deserialize)]
pub struct CachedUsage {
    pub usage: ProviderUsage,
    pub cached_at: i64, // Unix timestamp
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct PersistentCache {
    pub providers: HashMap<String, CachedUsage>,
    pub last_updated: Option<String>,
}

fn get_cache_path() -> Option<PathBuf> {
    std::env::var("APPDATA")
        .ok()
        .map(|app_data| PathBuf::from(app_data).join("TokenBar").join(CACHE_FILE))
}

fn ensure_cache_dir() -> Result<()> {
    if let Some(path) = get_cache_path() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

/// Load cached usage data from disk
pub fn load_cache() -> PersistentCache {
    let path = match get_cache_path() {
        Some(p) if p.exists() => p,
        _ => return PersistentCache::default(),
    };

    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(e) => {
            log::warn!("Failed to read cache file: {}", e);
            PersistentCache::default()
        }
    }
}

/// Save usage data to disk cache
pub fn save_cache(cache: &PersistentCache) -> Result<()> {
    ensure_cache_dir()?;

    let path = get_cache_path().ok_or_else(|| anyhow::anyhow!("Could not determine cache path"))?;
    let content = serde_json::to_string_pretty(cache)?;
    fs::write(path, content)?;

    Ok(())
}

/// Get cached usage for a provider if still valid
pub fn get_cached_provider(provider: Provider) -> Option<ProviderUsage> {
    let cache = load_cache();
    let key = provider_key(provider);

    cache.providers.get(key).and_then(|cached| {
        let now = chrono::Utc::now().timestamp();
        if now - cached.cached_at < CACHE_MAX_AGE_SECS {
            Some(cached.usage.clone())
        } else {
            None
        }
    })
}

/// Update cache with fresh usage data
pub fn update_cache(usages: &[ProviderUsage]) {
    let mut cache = load_cache();
    let now = chrono::Utc::now();

    for usage in usages {
        let key = provider_key(usage.provider);
        cache.providers.insert(
            key.to_string(),
            CachedUsage {
                usage: usage.clone(),
                cached_at: now.timestamp(),
            },
        );
    }

    cache.last_updated = Some(now.format("%Y-%m-%d %H:%M:%S UTC").to_string());

    if let Err(e) = save_cache(&cache) {
        log::warn!("Failed to save cache: {}", e);
    }
}

/// Get all cached usages (may be stale, includes timestamp)
pub fn get_all_cached() -> (Vec<ProviderUsage>, Option<String>) {
    let cache = load_cache();
    let usages: Vec<ProviderUsage> = cache
        .providers
        .values()
        .map(|c| c.usage.clone())
        .collect();
    (usages, cache.last_updated)
}

/// Check if we have any cached data
pub fn has_cached_data() -> bool {
    let cache = load_cache();
    !cache.providers.is_empty()
}

/// Clear all cached data
pub fn clear_cache() -> Result<()> {
    if let Some(path) = get_cache_path() {
        if path.exists() {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn provider_key(provider: Provider) -> &'static str {
    match provider {
        Provider::Anthropic => "anthropic",
        Provider::OpenAI => "openai",
        Provider::ElevenLabs => "elevenlabs",
        Provider::Groq => "groq",
    }
}
