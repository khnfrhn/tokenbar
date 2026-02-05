//! System tray tooltip and icon management

use crate::providers::ProviderUsage;
use tauri::{AppHandle, Manager};

/// Update the system tray tooltip with current usage stats
pub fn update_tooltip(app: &AppHandle, usages: &[ProviderUsage]) {
    let connected: Vec<_> = usages.iter().filter(|u| u.connected && u.error.is_none()).collect();

    if connected.is_empty() {
        set_tooltip(app, "TokenBar - No providers connected");
        return;
    }

    // Build tooltip with provider stats
    let mut parts: Vec<String> = Vec::new();

    for usage in connected.iter().take(3) {
        let name = match usage.provider.display_name() {
            "Anthropic" => "Claude",
            "OpenAI" => "GPT",
            "ElevenLabs" => "11Labs",
            other => other,
        };
        parts.push(format!("{}: {}%", name, usage.usage_percent as u8));
    }

    let tooltip = format!("TokenBar - {}", parts.join(" | "));
    set_tooltip(app, &tooltip);
}

fn set_tooltip(app: &AppHandle, tooltip: &str) {
    // Get the tray icon and update its tooltip
    if let Some(tray) = app.tray_by_id("main") {
        if let Err(e) = tray.set_tooltip(Some(tooltip)) {
            log::warn!("Failed to update tray tooltip: {}", e);
        }
    }
}

/// Get status level based on highest usage
#[allow(dead_code)]
pub fn get_status_level(usages: &[ProviderUsage]) -> StatusLevel {
    let max_percent = usages
        .iter()
        .filter(|u| u.connected && u.error.is_none())
        .map(|u| u.usage_percent)
        .fold(0.0, f64::max);

    if max_percent >= 80.0 {
        StatusLevel::Critical
    } else if max_percent >= 50.0 {
        StatusLevel::Warning
    } else {
        StatusLevel::Normal
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StatusLevel {
    Normal,
    Warning,
    Critical,
}
