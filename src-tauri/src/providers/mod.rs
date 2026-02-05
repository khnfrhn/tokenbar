//! Multi-provider API usage tracking

pub mod anthropic;
pub mod elevenlabs;
pub mod groq;
pub mod openai;

use serde::{Deserialize, Serialize};

/// Supported API providers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Anthropic,
    OpenAI,
    ElevenLabs,
    Groq,
}

impl Provider {
    pub fn display_name(&self) -> &'static str {
        match self {
            Provider::Anthropic => "Anthropic",
            Provider::OpenAI => "OpenAI",
            Provider::ElevenLabs => "ElevenLabs",
            Provider::Groq => "Groq",
        }
    }

    #[allow(dead_code)]
    pub fn key_prefix(&self) -> &'static str {
        match self {
            Provider::Anthropic => "sk-ant-",
            Provider::OpenAI => "sk-",
            Provider::ElevenLabs => "",
            Provider::Groq => "gsk_",
        }
    }

    pub fn key_hint(&self) -> &'static str {
        match self {
            Provider::Anthropic => "sk-ant-api... or sk-ant-admin...",
            Provider::OpenAI => "sk-proj-... or sk-...",
            Provider::ElevenLabs => "Your API key from elevenlabs.io",
            Provider::Groq => "gsk_...",
        }
    }

    pub fn console_url(&self) -> &'static str {
        match self {
            Provider::Anthropic => "https://console.anthropic.com/settings/keys",
            Provider::OpenAI => "https://platform.openai.com/api-keys",
            Provider::ElevenLabs => "https://elevenlabs.io/app/settings/api-keys",
            Provider::Groq => "https://console.groq.com/keys",
        }
    }

    pub fn all() -> Vec<Provider> {
        vec![
            Provider::Anthropic,
            Provider::OpenAI,
            Provider::ElevenLabs,
            Provider::Groq,
        ]
    }
}

/// Unified usage data across providers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderUsage {
    pub provider: Provider,
    /// Primary usage metric (percentage 0-100)
    pub usage_percent: f64,
    /// What the primary metric represents
    pub usage_label: String,
    /// Secondary info (credits, tokens, characters, etc.)
    pub usage_detail: String,
    /// When usage resets (human readable)
    pub reset_time: String,
    /// Additional metrics
    pub metrics: Vec<UsageMetric>,
    /// Is this provider connected?
    pub connected: bool,
    /// Any error message
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageMetric {
    pub label: String,
    pub used: f64,
    pub limit: f64,
    pub unit: String,
}

#[allow(dead_code)]
impl UsageMetric {
    pub fn percent(&self) -> f64 {
        if self.limit == 0.0 {
            0.0
        } else {
            (self.used / self.limit) * 100.0
        }
    }
}
