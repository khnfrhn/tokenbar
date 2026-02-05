//! Desktop notifications for usage thresholds

use crate::providers::{Provider, ProviderUsage};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

// Track which thresholds we've already notified about
lazy_static::lazy_static! {
    static ref NOTIFIED_THRESHOLDS: Mutex<HashMap<String, Vec<u8>>> = Mutex::new(HashMap::new());
}

const THRESHOLDS: &[(u8, &str, &str)] = &[
    (95, "CRITICAL", "is at 95% usage! Consider taking action."),
    (80, "WARNING", "has reached 80% usage."),
];

pub fn check_and_notify(app: &AppHandle, usages: &[ProviderUsage]) {
    let mut notified = match NOTIFIED_THRESHOLDS.lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };

    for usage in usages {
        if !usage.connected || usage.error.is_some() {
            continue;
        }

        let provider_key = format!("{:?}", usage.provider);
        let percent = usage.usage_percent as u8;

        // Get or create the notified thresholds for this provider
        let provider_notified = notified.entry(provider_key.clone()).or_insert_with(Vec::new);

        for &(threshold, level, message) in THRESHOLDS {
            // Skip if we haven't reached this threshold
            if percent < threshold {
                continue;
            }

            // Skip if we've already notified for this threshold
            if provider_notified.contains(&threshold) {
                continue;
            }

            // Send notification
            let title = format!("TokenBar: {} {}", usage.provider.display_name(), level);
            let body = format!("{} {}", usage.provider.display_name(), message);

            if let Err(e) = send_notification(app, &title, &body) {
                log::warn!("Failed to send notification: {}", e);
            } else {
                log::info!("Sent {} notification for {:?}", level, usage.provider);
                provider_notified.push(threshold);
            }
        }

        // Reset lower thresholds if usage has dropped
        if percent < 80 {
            provider_notified.retain(|&t| t > percent);
        }
    }
}

fn send_notification(app: &AppHandle, title: &str, body: &str) -> Result<(), String> {
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| e.to_string())
}

/// Reset notification state for a provider (e.g., when key is removed)
pub fn reset_provider(provider: Provider) {
    if let Ok(mut notified) = NOTIFIED_THRESHOLDS.lock() {
        notified.remove(&format!("{:?}", provider));
    }
}

/// Reset all notification state
#[allow(dead_code)]
pub fn reset_all() {
    if let Ok(mut notified) = NOTIFIED_THRESHOLDS.lock() {
        notified.clear();
    }
}
