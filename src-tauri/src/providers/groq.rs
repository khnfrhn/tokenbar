//! Groq API provider - Usage tracking

use super::{Provider, ProviderUsage, UsageMetric};
use anyhow::{anyhow, Result};
use reqwest::Client;

const API_BASE: &str = "https://api.groq.com/openai/v1";

pub struct GroqClient {
    client: Client,
}

impl GroqClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn validate_key(&self, api_key: &str) -> Result<bool> {
        let response = self.client
            .get(format!("{}/models", API_BASE))
            .header("Authorization", format!("Bearer {}", api_key))
            .send()
            .await?;

        Ok(response.status().is_success())
    }

    pub async fn fetch_usage(&self, api_key: &str) -> Result<ProviderUsage> {
        // Groq uses OpenAI-compatible API, fetch rate limits from headers
        let response = self.client
            .get(format!("{}/models", API_BASE))
            .header("Authorization", format!("Bearer {}", api_key))
            .send()
            .await?;

        if response.status() == 401 {
            return Err(anyhow!(
                "Authentication failed. Your API key may be invalid or revoked. \
                 Get your key at console.groq.com"
            ));
        }

        if response.status() == 429 {
            return Err(anyhow!(
                "Rate limited. Too many requests - please wait before retrying."
            ));
        }

        if !response.status().is_success() {
            return Err(anyhow!("Failed to fetch Groq data: {}", response.status()));
        }

        let headers = response.headers();

        // Groq provides rate limit info in headers
        let requests_remaining: u64 = parse_header(headers, "x-ratelimit-remaining-requests");
        let requests_limit: u64 = parse_header(headers, "x-ratelimit-limit-requests");
        let tokens_remaining: u64 = parse_header(headers, "x-ratelimit-remaining-tokens");
        let tokens_limit: u64 = parse_header(headers, "x-ratelimit-limit-tokens");

        let tokens_used = tokens_limit.saturating_sub(tokens_remaining);
        let requests_used = requests_limit.saturating_sub(requests_remaining);

        let tokens_pct = if tokens_limit > 0 {
            (tokens_used as f64 / tokens_limit as f64) * 100.0
        } else {
            0.0
        };

        let requests_pct = if requests_limit > 0 {
            (requests_used as f64 / requests_limit as f64) * 100.0
        } else {
            0.0
        };

        let max_pct = tokens_pct.max(requests_pct);

        Ok(ProviderUsage {
            provider: Provider::Groq,
            usage_percent: max_pct,
            usage_label: "Rate Limit".to_string(),
            usage_detail: format!(
                "Tokens: {}/{} · Requests: {}/{}",
                format_number(tokens_used),
                format_number(tokens_limit),
                requests_used,
                requests_limit
            ),
            reset_time: "~1 min".to_string(),
            metrics: vec![
                UsageMetric {
                    label: "Tokens".to_string(),
                    used: tokens_used as f64,
                    limit: tokens_limit as f64,
                    unit: "TPM".to_string(),
                },
                UsageMetric {
                    label: "Requests".to_string(),
                    used: requests_used as f64,
                    limit: requests_limit as f64,
                    unit: "RPM".to_string(),
                },
            ],
            connected: true,
            error: None,
        })
    }
}

fn parse_header(headers: &reqwest::header::HeaderMap, name: &str) -> u64 {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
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
