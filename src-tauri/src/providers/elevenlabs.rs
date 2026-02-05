//! ElevenLabs TTS API provider

use super::{Provider, ProviderUsage, UsageMetric};
use anyhow::{anyhow, Result};
use reqwest::Client;
use serde::Deserialize;

const API_BASE: &str = "https://api.elevenlabs.io";

#[derive(Debug, Deserialize)]
struct SubscriptionResponse {
    tier: String,
    character_count: u64,
    character_limit: u64,
    #[allow(dead_code)]
    can_extend_character_limit: bool,
    #[allow(dead_code)]
    allowed_to_extend_character_limit: bool,
    next_character_count_reset_unix: i64,
    #[allow(dead_code)]
    voice_limit: u32,
    max_voice_add_edits: u32,
    voice_add_edit_counter: u32,
    #[allow(dead_code)]
    professional_voice_limit: u32,
    #[allow(dead_code)]
    can_extend_voice_limit: bool,
    #[allow(dead_code)]
    can_use_instant_voice_cloning: bool,
    #[allow(dead_code)]
    can_use_professional_voice_cloning: bool,
    #[allow(dead_code)]
    available_models: Vec<serde_json::Value>,
    #[allow(dead_code)]
    status: String,
}

#[derive(Debug, Deserialize)]
struct UserResponse {
    subscription: SubscriptionResponse,
}

#[derive(Debug, Deserialize)]
struct BasicUserResponse {
    xi_api_key: Option<String>,
    #[serde(default)]
    subscription: Option<BasicSubscription>,
}

#[derive(Debug, Deserialize)]
struct BasicSubscription {
    tier: Option<String>,
    character_count: Option<u64>,
    character_limit: Option<u64>,
}

pub struct ElevenLabsClient {
    client: Client,
}

impl ElevenLabsClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn validate_key(&self, api_key: &str) -> Result<bool> {
        let response = self.client
            .get(format!("{}/v1/user", API_BASE))
            .header("xi-api-key", api_key)
            .send()
            .await?;

        Ok(response.status().is_success())
    }

    pub async fn fetch_usage(&self, api_key: &str) -> Result<ProviderUsage> {
        // Try the subscription endpoint first
        let result = self.fetch_subscription_usage(api_key).await;

        match result {
            Ok(usage) => Ok(usage),
            Err(e) => {
                log::warn!("Subscription API failed: {}, falling back to user endpoint", e);
                // Fall back to basic user endpoint
                self.fetch_user_fallback(api_key).await
            }
        }
    }

    async fn fetch_subscription_usage(&self, api_key: &str) -> Result<ProviderUsage> {
        let response = self.client
            .get(format!("{}/v1/user/subscription", API_BASE))
            .header("xi-api-key", api_key)
            .send()
            .await?;

        if response.status() == 401 {
            return Err(anyhow!(
                "Authentication failed. Your API key may be invalid or revoked. \
                 Get your key at elevenlabs.io/app/settings/api-keys"
            ));
        }

        if response.status() == 403 {
            return Err(anyhow!(
                "Access denied. Your account may not have access to this feature."
            ));
        }

        if response.status() == 429 {
            return Err(anyhow!(
                "Rate limited. Too many requests - please wait before retrying."
            ));
        }

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!(
                "Failed to fetch subscription info ({}): {}",
                status,
                if body.len() > 100 { &body[..100] } else { &body }
            ));
        }

        let sub: SubscriptionResponse = response.json().await
            .map_err(|e| anyhow!("Failed to parse subscription response: {}", e))?;

        self.build_usage_response(
            sub.character_count,
            sub.character_limit,
            &sub.tier,
            sub.next_character_count_reset_unix,
            sub.voice_add_edit_counter,
            sub.max_voice_add_edits,
        )
    }

    async fn fetch_user_fallback(&self, api_key: &str) -> Result<ProviderUsage> {
        let response = self.client
            .get(format!("{}/v1/user", API_BASE))
            .header("xi-api-key", api_key)
            .send()
            .await?;

        if response.status() == 401 {
            return Err(anyhow!(
                "Authentication failed. Your API key may be invalid or revoked. \
                 Get your key at elevenlabs.io/app/settings/api-keys"
            ));
        }

        if !response.status().is_success() {
            return Err(anyhow!(
                "Failed to fetch user info. ElevenLabs API may be experiencing issues."
            ));
        }

        // Try to parse as UserResponse first, then BasicUserResponse
        let body = response.text().await?;

        // Try full user response with embedded subscription
        if let Ok(user) = serde_json::from_str::<UserResponse>(&body) {
            let sub = user.subscription;
            return self.build_usage_response(
                sub.character_count,
                sub.character_limit,
                &sub.tier,
                sub.next_character_count_reset_unix,
                sub.voice_add_edit_counter,
                sub.max_voice_add_edits,
            );
        }

        // Try basic response
        if let Ok(basic) = serde_json::from_str::<BasicUserResponse>(&body) {
            if let Some(sub) = basic.subscription {
                return self.build_usage_response(
                    sub.character_count.unwrap_or(0),
                    sub.character_limit.unwrap_or(10000),
                    sub.tier.as_deref().unwrap_or("Unknown"),
                    0,
                    0,
                    0,
                );
            }
        }

        // Return connected but with limited info
        Ok(ProviderUsage {
            provider: Provider::ElevenLabs,
            usage_percent: 0.0,
            usage_label: "Connected".to_string(),
            usage_detail: "API key valid - usage data unavailable".to_string(),
            reset_time: String::new(),
            metrics: vec![],
            connected: true,
            error: None,
        })
    }

    fn build_usage_response(
        &self,
        chars_used: u64,
        chars_limit: u64,
        tier: &str,
        reset_unix: i64,
        voices_used: u32,
        voices_limit: u32,
    ) -> Result<ProviderUsage> {
        let chars_pct = if chars_limit > 0 {
            (chars_used as f64 / chars_limit as f64) * 100.0
        } else {
            0.0
        };

        // Format reset time
        let reset_time = if reset_unix > 0 {
            chrono::DateTime::from_timestamp(reset_unix, 0)
                .map(|dt| dt.format("%b %d").to_string())
                .unwrap_or_else(|| "Unknown".to_string())
        } else {
            "Unknown".to_string()
        };

        let mut metrics = vec![
            UsageMetric {
                label: "Characters".to_string(),
                used: chars_used as f64,
                limit: chars_limit as f64,
                unit: "chars".to_string(),
            },
        ];

        if voices_limit > 0 {
            metrics.push(UsageMetric {
                label: "Voices".to_string(),
                used: voices_used as f64,
                limit: voices_limit as f64,
                unit: "voices".to_string(),
            });
        }

        Ok(ProviderUsage {
            provider: Provider::ElevenLabs,
            usage_percent: chars_pct,
            usage_label: "Character Usage".to_string(),
            usage_detail: format!(
                "{} / {} characters - {} tier",
                format_number(chars_used),
                format_number(chars_limit),
                tier
            ),
            reset_time: if reset_time != "Unknown" {
                format!("Resets {}", reset_time)
            } else {
                String::new()
            },
            metrics,
            connected: true,
            error: None,
        })
    }
}

fn format_number(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}
