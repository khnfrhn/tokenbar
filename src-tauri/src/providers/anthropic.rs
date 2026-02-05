//! Anthropic (Claude) API provider - Usage tracking
//! Supports both regular API keys and Admin API keys for usage tracking

use super::{Provider, ProviderUsage, UsageMetric};
use anyhow::{anyhow, Result};
use chrono::Datelike;
use reqwest::Client;
use serde::Deserialize;

const API_BASE: &str = "https://api.anthropic.com";
const ADMIN_API_BASE: &str = "https://api.anthropic.com/v1/admin";
const API_VERSION: &str = "2023-06-01";

/// Check if the key is an Admin API key
fn is_admin_key(key: &str) -> bool {
    key.starts_with("sk-ant-admin")
}

#[derive(Debug, Deserialize)]
struct UsageResponse {
    data: Vec<UsageDay>,
}

#[derive(Debug, Deserialize)]
struct UsageDay {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    input_cached_tokens: Option<u64>,
}

// Admin API response structures
#[derive(Debug, Deserialize)]
struct AdminOrganization {
    id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct AdminOrgListResponse {
    data: Vec<AdminOrganization>,
}

#[derive(Debug, Deserialize)]
struct AdminUsageData {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
}

#[derive(Debug, Deserialize)]
struct AdminUsageResponse {
    data: Vec<AdminUsageData>,
}

pub struct AnthropicClient {
    client: Client,
}

impl AnthropicClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }
    
    pub async fn validate_key(&self, api_key: &str) -> Result<bool> {
        // Use the messages endpoint with a minimal request to validate
        let response = self.client
            .post(format!("{}/v1/messages", API_BASE))
            .header("x-api-key", api_key)
            .header("anthropic-version", API_VERSION)
            .header("content-type", "application/json")
            .body(r#"{"model":"claude-3-haiku-20240307","max_tokens":1,"messages":[{"role":"user","content":"hi"}]}"#)
            .send()
            .await?;

        let status = response.status();
        log::info!("Anthropic key validation status: {}", status);

        // Accept success or client errors (400 = bad request but key valid)
        // Reject 401 (unauthorized) or 403 (forbidden)
        Ok(status.is_success() || (status.is_client_error() && status.as_u16() != 401 && status.as_u16() != 403))
    }
    
    pub async fn fetch_usage(&self, api_key: &str) -> Result<ProviderUsage> {
        // Check if this is an Admin API key
        if is_admin_key(api_key) {
            log::info!("Using Admin API for Anthropic usage data");
            match self.fetch_admin_usage(api_key).await {
                Ok(usage) => return Ok(usage),
                Err(e) => {
                    log::warn!("Admin API failed: {}, falling back to rate limits", e);
                }
            }
        } else {
            // Try regular usage endpoint (requires admin permissions, usually fails)
            let now = chrono::Utc::now();
            let today = now.format("%Y-%m-%d").to_string();
            let month_start = now.format("%Y-%m-01").to_string();

            match self.fetch_usage_data(api_key, &month_start, &today).await {
                Ok((input_tokens, output_tokens)) => {
                    return Ok(self.build_usage_response(input_tokens, output_tokens));
                }
                Err(e) => {
                    log::warn!("Usage API failed: {}, falling back to rate limit check", e);
                }
            }
        }

        // Fall back to rate limit/tier info
        self.fetch_rate_limits(api_key).await
    }

    /// Fetch usage using Admin API key
    async fn fetch_admin_usage(&self, admin_key: &str) -> Result<ProviderUsage> {
        // First, get the organization ID
        let org_response = self.client
            .get(format!("{}/organizations", ADMIN_API_BASE))
            .header("x-api-key", admin_key)
            .header("anthropic-version", API_VERSION)
            .send()
            .await?;

        if !org_response.status().is_success() {
            let status = org_response.status();
            let body = org_response.text().await.unwrap_or_default();
            return Err(anyhow!("Failed to get organization: {} - {}", status, body));
        }

        let orgs: AdminOrgListResponse = org_response.json().await?;
        let org_id = orgs.data.first()
            .map(|o| o.id.clone())
            .ok_or_else(|| anyhow!("No organization found for this admin key"))?;

        log::info!("Found organization: {}", org_id);

        // Now fetch usage for this month
        let now = chrono::Utc::now();
        let month_start = now.format("%Y-%m-01").to_string();
        let today = now.format("%Y-%m-%d").to_string();

        let usage_url = format!(
            "{}/organizations/{}/usage?start_date={}&end_date={}&group_by=none",
            ADMIN_API_BASE, org_id, month_start, today
        );

        let usage_response = self.client
            .get(&usage_url)
            .header("x-api-key", admin_key)
            .header("anthropic-version", API_VERSION)
            .send()
            .await?;

        if !usage_response.status().is_success() {
            let status = usage_response.status();
            let body = usage_response.text().await.unwrap_or_default();
            return Err(anyhow!("Failed to fetch usage: {} - {}", status, body));
        }

        let usage: AdminUsageResponse = usage_response.json().await?;

        let mut total_input = 0u64;
        let mut total_output = 0u64;

        for day in usage.data {
            total_input += day.input_tokens;
            total_output += day.output_tokens;
        }

        Ok(self.build_usage_response(total_input, total_output))
    }

    /// Build a usage response from token counts
    fn build_usage_response(&self, input_tokens: u64, output_tokens: u64) -> ProviderUsage {
        // Estimate cost (Claude 3.5 Sonnet pricing as baseline)
        // Input: $3/MTok, Output: $15/MTok
        let cost_estimate = (input_tokens as f64 * 3.0 / 1_000_000.0)
            + (output_tokens as f64 * 15.0 / 1_000_000.0);

        // Default to $100/month as baseline
        let monthly_budget = 100.0;
        let usage_percent = (cost_estimate / monthly_budget * 100.0).min(100.0);

        ProviderUsage {
            provider: Provider::Anthropic,
            usage_percent,
            usage_label: "Monthly Usage".to_string(),
            usage_detail: format!(
                "In: {} · Out: {} · ~${:.2}",
                format_tokens(input_tokens),
                format_tokens(output_tokens),
                cost_estimate
            ),
            reset_time: format!("Resets {}", next_month_start()),
            metrics: vec![
                UsageMetric {
                    label: "Input Tokens".to_string(),
                    used: input_tokens as f64,
                    limit: 0.0,
                    unit: "tokens".to_string(),
                },
                UsageMetric {
                    label: "Output Tokens".to_string(),
                    used: output_tokens as f64,
                    limit: 0.0,
                    unit: "tokens".to_string(),
                },
                UsageMetric {
                    label: "Estimated Cost".to_string(),
                    used: cost_estimate,
                    limit: monthly_budget,
                    unit: "USD".to_string(),
                },
            ],
            connected: true,
            error: None,
        }
    }
    
    async fn fetch_usage_data(&self, api_key: &str, start_date: &str, end_date: &str) -> Result<(u64, u64)> {
        // Try the usage endpoint
        let url = format!(
            "{}/v1/usage?start_date={}&end_date={}&group_by=none",
            API_BASE, start_date, end_date
        );
        
        let response = self.client
            .get(&url)
            .header("x-api-key", api_key)
            .header("anthropic-version", API_VERSION)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            log::warn!("Usage API returned {}: {}", status, body);
            return Err(anyhow!("Usage API not available: {}", status));
        }
        
        let usage: UsageResponse = response.json().await?;
        
        let mut total_input = 0u64;
        let mut total_output = 0u64;
        
        for day in usage.data {
            total_input += day.input_tokens;
            total_output += day.output_tokens;
        }
        
        Ok((total_input, total_output))
    }
    
    async fn fetch_rate_limits(&self, api_key: &str) -> Result<ProviderUsage> {
        // Make a minimal request to get rate limit headers
        let response = self.client
            .post(format!("{}/v1/messages", API_BASE))
            .header("x-api-key", api_key)
            .header("anthropic-version", API_VERSION)
            .header("content-type", "application/json")
            .body(r#"{"model":"claude-3-haiku-20240307","max_tokens":1,"messages":[{"role":"user","content":"."}]}"#)
            .send()
            .await?;

        if response.status() == 401 {
            return Err(anyhow!(
                "Authentication failed. Your API key may be invalid or revoked. \
                 Check your key at console.anthropic.com"
            ));
        }

        if response.status() == 403 {
            return Err(anyhow!(
                "Access denied. Your API key may not have permission for this resource."
            ));
        }

        if response.status() == 429 {
            return Err(anyhow!(
                "Rate limited. Too many requests - please wait a moment before retrying."
            ));
        }

        let headers = response.headers();

        let input_remaining: u64 = parse_header(headers, "anthropic-ratelimit-input-tokens-remaining");
        let input_limit: u64 = parse_header(headers, "anthropic-ratelimit-input-tokens-limit");
        let output_remaining: u64 = parse_header(headers, "anthropic-ratelimit-output-tokens-remaining");
        let output_limit: u64 = parse_header(headers, "anthropic-ratelimit-output-tokens-limit");
        let requests_remaining: u64 = parse_header(headers, "anthropic-ratelimit-requests-remaining");
        let requests_limit: u64 = parse_header(headers, "anthropic-ratelimit-requests-limit");

        // Determine tier based on rate limits
        // Tier 1: 20K input/min, Tier 2: 40K, Tier 3: 80K, Tier 4: 200K+
        let tier = if input_limit >= 200_000 {
            "Tier 4"
        } else if input_limit >= 80_000 {
            "Tier 3"
        } else if input_limit >= 40_000 {
            "Tier 2"
        } else {
            "Tier 1"
        };

        // Show tier capacity as the percentage (how capable your tier is)
        // This is stable and meaningful - shows your account's capability level
        let tier_capacity = match tier {
            "Tier 4" => 100.0,
            "Tier 3" => 75.0,
            "Tier 2" => 50.0,
            _ => 25.0,
        };

        // Detail shows your rate limits
        let detail = format!(
            "{} · {} in / {} out per min",
            tier,
            format_tokens(input_limit),
            format_tokens(output_limit)
        );

        Ok(ProviderUsage {
            provider: Provider::Anthropic,
            usage_percent: tier_capacity,
            usage_label: "API Tier".to_string(),
            usage_detail: detail,
            reset_time: format!("{}/min requests", requests_limit),
            metrics: vec![
                UsageMetric {
                    label: "Input Limit".to_string(),
                    used: input_limit as f64,
                    limit: 400_000.0, // Tier 4 max as reference
                    unit: "tokens/min".to_string(),
                },
                UsageMetric {
                    label: "Output Limit".to_string(),
                    used: output_limit as f64,
                    limit: 80_000.0, // Tier 4 max as reference
                    unit: "tokens/min".to_string(),
                },
                UsageMetric {
                    label: "Request Limit".to_string(),
                    used: requests_limit as f64,
                    limit: 4000.0, // Tier 4 max as reference
                    unit: "req/min".to_string(),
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

fn format_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn format_reset_time(iso: &str) -> String {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(iso) {
        let now = chrono::Utc::now();
        let duration = dt.signed_duration_since(now);
        
        if duration.num_seconds() <= 0 {
            return "Now".to_string();
        }
        
        let mins = duration.num_minutes();
        let secs = duration.num_seconds() % 60;
        
        if mins > 0 {
            format!("{}m {}s", mins, secs)
        } else {
            format!("{}s", secs)
        }
    } else {
        iso.to_string()
    }
}

fn next_month_start() -> String {
    let now = chrono::Utc::now();
    let next = if now.month() == 12 {
        chrono::NaiveDate::from_ymd_opt(now.year() + 1, 1, 1)
    } else {
        chrono::NaiveDate::from_ymd_opt(now.year(), now.month() + 1, 1)
    };
    
    next.map(|d| d.format("%b %d").to_string())
        .unwrap_or_else(|| "Next month".to_string())
}
