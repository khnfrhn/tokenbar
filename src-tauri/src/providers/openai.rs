//! OpenAI (ChatGPT) API provider - Usage tracking

use super::{Provider, ProviderUsage, UsageMetric};
use anyhow::{anyhow, Result};
use chrono::Datelike;
use reqwest::Client;
use serde::Deserialize;

const API_BASE: &str = "https://api.openai.com";

#[derive(Debug, Deserialize)]
struct BillingUsage {
    total_usage: f64, // in cents
}

#[derive(Debug, Deserialize)]
struct Subscription {
    hard_limit_usd: Option<f64>,
    soft_limit_usd: Option<f64>,
}

pub struct OpenAIClient {
    client: Client,
}

impl OpenAIClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }
    
    pub async fn validate_key(&self, api_key: &str) -> Result<bool> {
        let response = self.client
            .get(format!("{}/v1/models", API_BASE))
            .header("Authorization", format!("Bearer {}", api_key))
            .send()
            .await?;
        
        Ok(response.status().is_success())
    }
    
    pub async fn fetch_usage(&self, api_key: &str) -> Result<ProviderUsage> {
        // Get current month's usage from billing API
        let now = chrono::Utc::now();
        let start_date = now.format("%Y-%m-01").to_string();
        let end_date = (now + chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
        
        // Try billing/usage endpoint
        let usage_result = self.fetch_billing_usage(api_key, &start_date, &end_date).await;
        let subscription = self.fetch_subscription(api_key).await.ok();
        
        match usage_result {
            Ok(usage_cents) => {
                let usage_dollars = usage_cents / 100.0;
                let limit = subscription
                    .and_then(|s| s.hard_limit_usd.or(s.soft_limit_usd))
                    .unwrap_or(120.0); // Default $120 limit
                
                let usage_percent = (usage_dollars / limit * 100.0).min(100.0);
                
                Ok(ProviderUsage {
                    provider: Provider::OpenAI,
                    usage_percent,
                    usage_label: "Monthly Usage".to_string(),
                    usage_detail: format!("${:.2} / ${:.0} this month", usage_dollars, limit),
                    reset_time: format!("Resets {}", next_month_start()),
                    metrics: vec![
                        UsageMetric {
                            label: "Spend".to_string(),
                            used: usage_dollars,
                            limit,
                            unit: "USD".to_string(),
                        },
                    ],
                    connected: true,
                    error: None,
                })
            }
            Err(e) => {
                log::warn!("Billing API failed: {}, falling back to rate limits", e);
                self.fetch_rate_limits(api_key).await
            }
        }
    }
    
    async fn fetch_billing_usage(&self, api_key: &str, start_date: &str, end_date: &str) -> Result<f64> {
        let url = format!(
            "{}/v1/dashboard/billing/usage?start_date={}&end_date={}",
            API_BASE, start_date, end_date
        );
        
        let response = self.client
            .get(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .send()
            .await?;
        
        if !response.status().is_success() {
            let status = response.status();
            return Err(anyhow!("Billing API error: {}", status));
        }
        
        let usage: BillingUsage = response.json().await?;
        Ok(usage.total_usage)
    }
    
    async fn fetch_subscription(&self, api_key: &str) -> Result<Subscription> {
        let response = self.client
            .get(format!("{}/v1/dashboard/billing/subscription", API_BASE))
            .header("Authorization", format!("Bearer {}", api_key))
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Err(anyhow!("Subscription API error"));
        }
        
        let sub: Subscription = response.json().await?;
        Ok(sub)
    }
    
    async fn fetch_rate_limits(&self, api_key: &str) -> Result<ProviderUsage> {
        // Make a request to get rate limit headers
        let response = self.client
            .get(format!("{}/v1/models", API_BASE))
            .header("Authorization", format!("Bearer {}", api_key))
            .send()
            .await?;

        if response.status() == 401 {
            return Err(anyhow!(
                "Authentication failed. Your API key may be invalid or revoked. \
                 Check your key at platform.openai.com/api-keys"
            ));
        }

        if response.status() == 403 {
            return Err(anyhow!(
                "Access denied. Your API key may not have sufficient permissions."
            ));
        }

        if response.status() == 429 {
            return Err(anyhow!(
                "Rate limited. Too many requests - please wait before retrying."
            ));
        }

        let headers = response.headers();

        let requests_limit: u64 = parse_header(headers, "x-ratelimit-limit-requests");
        let tokens_limit: u64 = parse_header(headers, "x-ratelimit-limit-tokens");

        // Determine tier based on rate limits (approximate)
        // Free: 3 RPM, 40K TPM | Tier 1: 500 RPM, 30K TPM | Tier 2: 5000 RPM, 450K TPM
        let tier = if tokens_limit >= 450_000 {
            "Tier 2+"
        } else if tokens_limit >= 30_000 || requests_limit >= 500 {
            "Tier 1"
        } else {
            "Free"
        };

        // Show tier capacity
        let tier_capacity = match tier {
            "Tier 2+" => 100.0,
            "Tier 1" => 50.0,
            _ => 25.0,
        };

        Ok(ProviderUsage {
            provider: Provider::OpenAI,
            usage_percent: tier_capacity,
            usage_label: "API Tier".to_string(),
            usage_detail: format!(
                "{} · {} TPM · {} RPM",
                tier,
                format_number(tokens_limit),
                format_number(requests_limit)
            ),
            reset_time: "Check platform.openai.com/usage".to_string(),
            metrics: vec![
                UsageMetric {
                    label: "Token Limit".to_string(),
                    used: tokens_limit as f64,
                    limit: 2_000_000.0, // Tier 5 as reference
                    unit: "TPM".to_string(),
                },
                UsageMetric {
                    label: "Request Limit".to_string(),
                    used: requests_limit as f64,
                    limit: 10_000.0, // Tier 5 as reference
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
