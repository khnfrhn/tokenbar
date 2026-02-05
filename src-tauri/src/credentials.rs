//! Credential storage using Windows Credential Manager (via keyring crate)

use crate::providers::Provider;
use anyhow::{anyhow, Result};
use keyring::Entry;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const SERVICE_NAME: &str = "TokenBar";

fn provider_key(provider: Provider) -> &'static str {
    match provider {
        Provider::Anthropic => "anthropic",
        Provider::OpenAI => "openai",
        Provider::ElevenLabs => "elevenlabs",
        Provider::Groq => "groq",
    }
}

fn get_keyring_entry(provider: Provider) -> Result<Entry> {
    Entry::new(SERVICE_NAME, provider_key(provider))
        .map_err(|e| anyhow!("Failed to access credential store: {}", e))
}

// ============================================================================
// Migration from old XOR-encoded file storage
// ============================================================================

fn get_old_credentials_path() -> Option<PathBuf> {
    std::env::var("APPDATA")
        .ok()
        .map(|app_data| PathBuf::from(app_data).join("TokenBar").join("credentials.json"))
}

fn decode_old_content(encoded: &str) -> String {
    let key: u8 = 0x5A;
    match base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded) {
        Ok(bytes) => {
            let decoded: Vec<u8> = bytes.iter().map(|b| b ^ key).collect();
            String::from_utf8_lossy(&decoded).to_string()
        }
        Err(_) => String::new(),
    }
}

fn load_old_credentials() -> HashMap<String, String> {
    let path = match get_old_credentials_path() {
        Some(p) if p.exists() => p,
        _ => return HashMap::new(),
    };

    match fs::read_to_string(&path) {
        Ok(content) => {
            let decoded = decode_old_content(&content);
            serde_json::from_str(&decoded).unwrap_or_default()
        }
        Err(_) => HashMap::new(),
    }
}

/// Migrate credentials from old XOR-encoded file to Windows Credential Manager
pub fn migrate_from_legacy() -> Result<()> {
    let old_creds = load_old_credentials();

    if old_creds.is_empty() {
        return Ok(());
    }

    log::info!("Migrating {} credentials from legacy storage...", old_creds.len());

    let providers = [
        (Provider::Anthropic, "anthropic"),
        (Provider::OpenAI, "openai"),
        (Provider::ElevenLabs, "elevenlabs"),
        (Provider::Groq, "groq"),
    ];

    for (provider, key) in providers {
        if let Some(api_key) = old_creds.get(key) {
            // Only migrate if not already in keyring
            if get_api_key(provider).is_err() {
                if let Err(e) = store_api_key_internal(provider, api_key) {
                    log::warn!("Failed to migrate {} key: {}", key, e);
                } else {
                    log::info!("Migrated {} key to secure storage", key);
                }
            }
        }
    }

    // Delete old credentials file after successful migration
    if let Some(old_path) = get_old_credentials_path() {
        if old_path.exists() {
            if let Err(e) = fs::remove_file(&old_path) {
                log::warn!("Failed to remove old credentials file: {}", e);
            } else {
                log::info!("Removed legacy credentials file");
            }
        }
    }

    Ok(())
}

// ============================================================================
// Validation
// ============================================================================

/// Validate API key format for a provider
pub fn validate_key_format(provider: Provider, key: &str) -> Result<()> {
    let key = key.trim();

    if key.is_empty() {
        return Err(anyhow!("API key cannot be empty"));
    }

    match provider {
        Provider::Anthropic => {
            if key.starts_with("sk-ant-oat") {
                return Err(anyhow!(
                    "OAuth tokens from Claude Desktop are not supported. \
                     Please use an API key from console.anthropic.com"
                ));
            }
            // Accept both regular API keys (sk-ant-api...) and Admin API keys (sk-ant-admin...)
            if !key.starts_with("sk-ant-api") && !key.starts_with("sk-ant-admin") {
                return Err(anyhow!(
                    "Invalid Anthropic API key format. \
                     Keys should start with 'sk-ant-api...' or 'sk-ant-admin...' \
                     Get your key at console.anthropic.com"
                ));
            }
        }
        Provider::OpenAI => {
            if !key.starts_with("sk-") {
                return Err(anyhow!(
                    "Invalid OpenAI API key format. \
                     Keys should start with 'sk-...' \
                     Get your key at platform.openai.com/api-keys"
                ));
            }
        }
        Provider::ElevenLabs => {
            if key.len() < 20 {
                return Err(anyhow!(
                    "Invalid ElevenLabs API key. Key appears too short (minimum 20 characters). \
                     Get your key at elevenlabs.io/app/settings/api-keys"
                ));
            }
        }
        Provider::Groq => {
            if !key.starts_with("gsk_") {
                return Err(anyhow!(
                    "Invalid Groq API key format. \
                     Keys should start with 'gsk_...' \
                     Get your key at console.groq.com/keys"
                ));
            }
        }
    }
    Ok(())
}

// ============================================================================
// Core credential operations
// ============================================================================

/// Internal store function (no validation)
fn store_api_key_internal(provider: Provider, key: &str) -> Result<()> {
    let entry = get_keyring_entry(provider)?;
    entry
        .set_password(key)
        .map_err(|e| anyhow!("Failed to store API key in credential manager: {}", e))
}

/// Store an API key for a provider (validates format first)
pub fn store_api_key(provider: Provider, key: &str) -> Result<()> {
    let key = key.trim();
    validate_key_format(provider, key)?;
    store_api_key_internal(provider, key)?;
    log::info!("API key stored securely for {:?}", provider);

    // Verify we can read it back
    match get_api_key(provider) {
        Ok(_) => log::info!("Verified: can read back API key for {:?}", provider),
        Err(e) => log::error!("WARNING: Stored key but can't read it back for {:?}: {}", provider, e),
    }

    Ok(())
}

/// Retrieve the stored API key for a provider
pub fn get_api_key(provider: Provider) -> Result<String> {
    log::info!("get_api_key called for {:?}", provider);
    let entry = get_keyring_entry(provider)?;
    match entry.get_password() {
        Ok(password) => {
            log::info!("get_api_key succeeded for {:?} (key length: {})", provider, password.len());
            Ok(password)
        }
        Err(e) => {
            log::info!("get_api_key failed for {:?}: {:?}", provider, e);
            Err(match e {
                keyring::Error::NoEntry => anyhow!("No API key stored for {:?}", provider),
                keyring::Error::Ambiguous(_) => anyhow!("Multiple credentials found for {:?}", provider),
                _ => anyhow!("Failed to retrieve API key: {}", e),
            })
        }
    }
}

/// Check if an API key is stored for a provider
pub fn has_api_key(provider: Provider) -> bool {
    let result = get_api_key(provider).is_ok();
    log::info!("has_api_key({:?}) = {}", provider, result);
    result
}

/// Delete the stored API key for a provider
pub fn delete_api_key(provider: Provider) -> Result<()> {
    let entry = get_keyring_entry(provider)?;
    match entry.delete_credential() {
        Ok(_) => {
            log::info!("API key deleted for {:?}", provider);
            Ok(())
        }
        Err(keyring::Error::NoEntry) => {
            // Already deleted, that's fine
            Ok(())
        }
        Err(e) => Err(anyhow!("Failed to delete API key: {}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_anthropic_key() {
        assert!(validate_key_format(Provider::Anthropic, "sk-ant-api123").is_ok());
        assert!(validate_key_format(Provider::Anthropic, "sk-ant-oat123").is_err());
        assert!(validate_key_format(Provider::Anthropic, "invalid").is_err());
        assert!(validate_key_format(Provider::Anthropic, "").is_err());
    }

    #[test]
    fn test_validate_openai_key() {
        assert!(validate_key_format(Provider::OpenAI, "sk-abc123").is_ok());
        assert!(validate_key_format(Provider::OpenAI, "invalid").is_err());
    }

    #[test]
    fn test_validate_elevenlabs_key() {
        assert!(validate_key_format(Provider::ElevenLabs, "12345678901234567890").is_ok());
        assert!(validate_key_format(Provider::ElevenLabs, "short").is_err());
    }
}
