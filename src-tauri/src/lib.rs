mod cache;
mod credentials;
mod history;
mod notifications;
mod providers;
mod tray;

use providers::{Provider, ProviderUsage};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State,
};
use tokio::runtime::Runtime;

// In-memory cache for results (short-term)
struct UsageCache {
    data: HashMap<Provider, ProviderUsage>,
    last_fetch: Option<Instant>,
}

impl Default for UsageCache {
    fn default() -> Self {
        Self {
            data: HashMap::new(),
            last_fetch: None,
        }
    }
}

/// Response for all providers
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AllUsageData {
    providers: Vec<ProviderUsage>,
    #[serde(rename = "lastUpdated")]
    last_updated: String,
    #[serde(rename = "fromCache")]
    from_cache: bool,
}

/// Provider info for frontend
#[derive(Debug, Serialize, Deserialize)]
pub struct ProviderInfo {
    id: String,
    name: String,
    connected: bool,
    #[serde(rename = "keyHint")]
    key_hint: String,
    #[serde(rename = "consoleUrl")]
    console_url: String,
}

// ============ Provider Fetching ============

async fn fetch_provider_usage(provider: Provider) -> ProviderUsage {
    log::info!("Fetching usage for {:?}", provider);

    let api_key = match credentials::get_api_key(provider) {
        Ok(key) => {
            log::info!("Got API key for {:?}", provider);
            key
        }
        Err(e) => {
            log::info!("No API key for {:?}: {}", provider, e);
            return ProviderUsage {
                provider,
                usage_percent: 0.0,
                usage_label: "Not Connected".to_string(),
                usage_detail: "Add your API key to track usage".to_string(),
                reset_time: String::new(),
                metrics: vec![],
                connected: false,
                error: None,
            };
        }
    };

    let result = match provider {
        Provider::Anthropic => {
            let client = providers::anthropic::AnthropicClient::new();
            client.fetch_usage(&api_key).await
        }
        Provider::OpenAI => {
            let client = providers::openai::OpenAIClient::new();
            client.fetch_usage(&api_key).await
        }
        Provider::ElevenLabs => {
            let client = providers::elevenlabs::ElevenLabsClient::new();
            client.fetch_usage(&api_key).await
        }
        Provider::Groq => {
            let client = providers::groq::GroqClient::new();
            client.fetch_usage(&api_key).await
        }
    };

    match result {
        Ok(usage) => {
            log::info!(
                "Successfully fetched usage for {:?}: {}%",
                provider,
                usage.usage_percent
            );
            usage
        }
        Err(e) => {
            log::error!("Failed to fetch usage for {:?}: {}", provider, e);
            ProviderUsage {
                provider,
                usage_percent: 0.0,
                usage_label: "Error".to_string(),
                usage_detail: e.to_string(),
                reset_time: String::new(),
                metrics: vec![],
                connected: true,
                error: Some(e.to_string()),
            }
        }
    }
}

async fn validate_provider_key(provider: Provider, key: &str) -> bool {
    match provider {
        Provider::Anthropic => {
            let client = providers::anthropic::AnthropicClient::new();
            client.validate_key(key).await.unwrap_or(false)
        }
        Provider::OpenAI => {
            let client = providers::openai::OpenAIClient::new();
            client.validate_key(key).await.unwrap_or(false)
        }
        Provider::ElevenLabs => {
            let client = providers::elevenlabs::ElevenLabsClient::new();
            client.validate_key(key).await.unwrap_or(false)
        }
        Provider::Groq => {
            let client = providers::groq::GroqClient::new();
            client.validate_key(key).await.unwrap_or(false)
        }
    }
}

// ============ Tauri Commands ============

#[tauri::command]
fn get_providers() -> Vec<ProviderInfo> {
    log::info!("get_providers called");
    Provider::all()
        .into_iter()
        .map(|p| {
            let connected = credentials::has_api_key(p);
            log::info!("Provider {:?}: connected={}", p, connected);
            ProviderInfo {
                id: format!("{:?}", p).to_lowercase(),
                name: p.display_name().to_string(),
                connected,
                key_hint: p.key_hint().to_string(),
                console_url: p.console_url().to_string(),
            }
        })
        .collect()
}

#[tauri::command]
fn get_usage(
    app: AppHandle,
    memory_cache: State<'_, Mutex<UsageCache>>,
) -> Result<AllUsageData, String> {
    let mut cache_guard = memory_cache.lock().map_err(|e| e.to_string())?;

    // Check in-memory cache validity (30 seconds)
    if let Some(last_fetch) = cache_guard.last_fetch {
        if last_fetch.elapsed() < Duration::from_secs(30) && !cache_guard.data.is_empty() {
            let providers: Vec<ProviderUsage> = cache_guard.data.values().cloned().collect();
            return Ok(AllUsageData {
                providers,
                last_updated: chrono::Utc::now()
                    .format("%Y-%m-%d %H:%M:%S UTC")
                    .to_string(),
                from_cache: true,
            });
        }
    }

    // Try to load from persistent cache on first run (shows instant data)
    if cache_guard.last_fetch.is_none() && cache::has_cached_data() {
        let (cached_providers, last_updated) = cache::get_all_cached();
        if !cached_providers.is_empty() {
            // Load from persistent cache for instant display
            for usage in &cached_providers {
                cache_guard.data.insert(usage.provider, usage.clone());
            }
            cache_guard.last_fetch = Some(Instant::now() - Duration::from_secs(25)); // Will refresh soon

            return Ok(AllUsageData {
                providers: cached_providers,
                last_updated: last_updated.unwrap_or_else(|| "Unknown".to_string()),
                from_cache: true,
            });
        }
    }

    // Fetch fresh data
    let rt = Runtime::new().map_err(|e| e.to_string())?;

    let providers: Vec<ProviderUsage> = rt.block_on(async {
        let mut results = Vec::new();
        for provider in Provider::all() {
            results.push(fetch_provider_usage(provider).await);
        }
        results
    });

    // Update in-memory cache
    for usage in &providers {
        cache_guard.data.insert(usage.provider, usage.clone());
    }
    cache_guard.last_fetch = Some(Instant::now());

    // Update persistent cache
    cache::update_cache(&providers);

    // Record usage history for trends
    history::record_usage(&providers);

    // Check for threshold notifications
    notifications::check_and_notify(&app, &providers);

    // Update tray tooltip with current stats
    tray::update_tooltip(&app, &providers);

    let last_updated = chrono::Utc::now()
        .format("%Y-%m-%d %H:%M:%S UTC")
        .to_string();

    Ok(AllUsageData {
        providers,
        last_updated,
        from_cache: false,
    })
}

#[tauri::command]
fn force_refresh(
    app: AppHandle,
    memory_cache: State<'_, Mutex<UsageCache>>,
) -> Result<AllUsageData, String> {
    // Clear in-memory cache
    if let Ok(mut cache_guard) = memory_cache.lock() {
        cache_guard.data.clear();
        cache_guard.last_fetch = None;
    }

    // Fetch fresh (will also update persistent cache)
    let rt = Runtime::new().map_err(|e| e.to_string())?;

    let providers: Vec<ProviderUsage> = rt.block_on(async {
        let mut results = Vec::new();
        for provider in Provider::all() {
            results.push(fetch_provider_usage(provider).await);
        }
        results
    });

    // Update in-memory cache
    if let Ok(mut cache_guard) = memory_cache.lock() {
        for usage in &providers {
            cache_guard.data.insert(usage.provider, usage.clone());
        }
        cache_guard.last_fetch = Some(Instant::now());
    }

    // Update persistent cache
    cache::update_cache(&providers);

    // Check for threshold notifications
    notifications::check_and_notify(&app, &providers);

    // Update tray tooltip with current stats
    tray::update_tooltip(&app, &providers);

    let last_updated = chrono::Utc::now()
        .format("%Y-%m-%d %H:%M:%S UTC")
        .to_string();

    Ok(AllUsageData {
        providers,
        last_updated,
        from_cache: false,
    })
}

/// Get cached data only (for instant display on startup)
#[tauri::command]
fn get_cached_usage() -> Option<AllUsageData> {
    if !cache::has_cached_data() {
        return None;
    }

    let (providers, last_updated) = cache::get_all_cached();
    if providers.is_empty() {
        return None;
    }

    Some(AllUsageData {
        providers,
        last_updated: last_updated.unwrap_or_else(|| "Cached".to_string()),
        from_cache: true,
    })
}

#[tauri::command]
fn save_api_key(provider: String, key: String) -> Result<bool, String> {
    log::info!("save_api_key called for provider: {}", provider);

    let provider = parse_provider(&provider)?;

    // Validate format first
    log::info!("Validating key format...");
    credentials::validate_key_format(provider, &key).map_err(|e| {
        log::error!("Key format validation failed: {}", e);
        e.to_string()
    })?;

    // Validate with API
    log::info!("Validating key with API...");
    let rt = Runtime::new().map_err(|e| e.to_string())?;
    let is_valid = rt.block_on(validate_provider_key(provider, &key));

    if !is_valid {
        log::error!("API key validation failed for {:?}", provider);
        return Err(
            "API key validation failed. The key format is correct but authentication failed. \
             Please verify your key is active and has the required permissions."
                .to_string(),
        );
    }

    // Store it
    log::info!("Storing API key...");
    credentials::store_api_key(provider, &key).map_err(|e| {
        log::error!("Failed to store API key: {}", e);
        e.to_string()
    })?;

    log::info!("API key saved successfully for {:?}", provider);
    Ok(true)
}

#[tauri::command]
fn has_api_key(provider: String) -> Result<bool, String> {
    let provider = parse_provider(&provider)?;
    Ok(credentials::has_api_key(provider))
}

#[tauri::command]
fn remove_api_key(provider: String) -> Result<bool, String> {
    let provider = parse_provider(&provider)?;
    credentials::delete_api_key(provider).map_err(|e| e.to_string())?;
    // Reset notification state for this provider
    notifications::reset_provider(provider);
    Ok(true)
}

fn parse_provider(s: &str) -> Result<Provider, String> {
    match s.to_lowercase().as_str() {
        "anthropic" => Ok(Provider::Anthropic),
        "openai" => Ok(Provider::OpenAI),
        "elevenlabs" => Ok(Provider::ElevenLabs),
        "groq" => Ok(Provider::Groq),
        _ => Err(format!("Unknown provider: {}", s)),
    }
}

// ============ History Commands ============

#[tauri::command]
fn get_usage_history() -> std::collections::HashMap<String, Vec<history::HistoryEntry>> {
    history::get_all_history()
}

// ============ Autostart Commands ============

#[tauri::command]
fn get_autostart_enabled(app: AppHandle) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch()
        .is_enabled()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart_enabled(app: AppHandle, enabled: bool) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    let autostart = app.autolaunch();

    if enabled {
        autostart.enable().map_err(|e| e.to_string())?;
    } else {
        autostart.disable().map_err(|e| e.to_string())?;
    }

    Ok(enabled)
}

// ============ App Entry ============

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(Mutex::new(UsageCache::default()))
        .invoke_handler(tauri::generate_handler![
            get_providers,
            get_usage,
            get_cached_usage,
            force_refresh,
            save_api_key,
            has_api_key,
            remove_api_key,
            get_autostart_enabled,
            set_autostart_enabled,
            get_usage_history
        ])
        .setup(|app| {
            // Set up logging in debug mode
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Migrate credentials from legacy XOR-encoded file to Windows Credential Manager
            if let Err(e) = credentials::migrate_from_legacy() {
                log::warn!("Credential migration failed: {}", e);
            }

            // Register global shortcut (Ctrl+Shift+T to toggle window)
            #[cfg(desktop)]
            {
                use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

                let shortcut: Shortcut = "ctrl+shift+t".parse().unwrap();
                let app_handle = app.handle().clone();

                if let Err(e) = app.global_shortcut().on_shortcut(shortcut, move |_app, _shortcut, _event| {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        if window.is_visible().unwrap_or(false) {
                            let _ = window.hide();
                        } else {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                }) {
                    log::warn!("Failed to register global shortcut: {}", e);
                }
            }

            // Create the tray menu
            let quit_item = MenuItem::with_id(app, "quit", "Quit TokenBar", true, None::<&str>)?;
            let show_item = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let refresh_item = MenuItem::with_id(app, "refresh", "Refresh", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &refresh_item, &quit_item])?;

            let icon = app.default_window_icon().cloned().expect("no default icon");

            let _tray = TrayIconBuilder::with_id("main")
                .icon(icon)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("TokenBar - API Usage Monitor")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        app.exit(0);
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "refresh" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("refresh-usage", ());
                        }
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) {
                                let _ = window.hide();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
