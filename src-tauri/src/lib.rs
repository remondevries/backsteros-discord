mod actions;
mod discord;
mod hotkeys;
mod state;

use std::sync::atomic::{AtomicU32, Ordering};

use discord::WINDOW_LABEL;
use tauri::{TitleBarStyle, WebviewUrl, WebviewWindowBuilder};

const DISCORD_APP_URL: &str = "https://discord.com/app";

/// Discord rejects Tauri's default WebKit UA as "Unsupported Browser" for voice/WebRTC.
fn discord_user_agent() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        return "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    }
    #[cfg(target_os = "windows")]
    {
        return "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    }
    #[cfg(target_os = "linux")]
    {
        return "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        return "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    }
}

fn initialization_script() -> String {
    let css = include_str!("../resources/inject/minimal.css");
    let toolbar_css = include_str!("../resources/inject/toolbar.css");
    let chrome_css = include_str!("../resources/inject/chrome.css");
    let bootstrap = include_str!("../resources/inject/bootstrap.js");
    let css_json = serde_json::to_string(css).expect("css json");
    let toolbar_css_json = serde_json::to_string(toolbar_css).expect("toolbar css json");
    let chrome_css_json = serde_json::to_string(chrome_css).expect("chrome css json");

    format!(
        r#"
if (window.location.hostname === 'discord.com') {{
  window.__DISCORD_MINIMAL_CSS = {css_json};
  window.__DISCORD_MINIMAL_TOOLBAR_CSS = {toolbar_css_json};
  window.__DISCORD_MINIMAL_CHROME_CSS = {chrome_css_json};
  {bootstrap}
}}
"#
    )
}

fn create_main_window(app: &tauri::App) -> tauri::Result<()> {
    let app_handle = app.handle().clone();
    static POPUP_COUNTER: AtomicU32 = AtomicU32::new(0);

    let mut builder = WebviewWindowBuilder::new(
        app,
        WINDOW_LABEL,
        WebviewUrl::External(DISCORD_APP_URL.parse().expect("valid discord url")),
    )
    .title("Discord Minimal")
    .inner_size(1200.0, 800.0)
    .min_inner_size(940.0, 500.0)
    .initialization_script(initialization_script())
    .user_agent(discord_user_agent())
    .devtools(true);

    #[cfg(target_os = "macos")]
    {
        builder = builder
            .title_bar_style(TitleBarStyle::Overlay)
            .hidden_title(true)
            .traffic_light_position(tauri::LogicalPosition::new(14.0, 14.0));
    }

    builder
        .on_document_title_changed(|window, title| {
            let _ = window.set_title(&title);
        })
    .on_new_window(move |url, features| {
        let label = format!("popup-{}", POPUP_COUNTER.fetch_add(1, Ordering::Relaxed));

        match WebviewWindowBuilder::new(
            &app_handle,
            &label,
            WebviewUrl::External(url.clone()),
        )
        .window_features(features)
        .title(url.as_str())
        .user_agent(discord_user_agent())
        .build()
        {
            Ok(window) => tauri::webview::NewWindowResponse::Create { window },
            Err(error) => {
                eprintln!("Failed to open popup window: {error}");
                tauri::webview::NewWindowResponse::Deny
            }
        }
    })
        .build()?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(state::AppState::new(true))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            actions::get_minimal_mode,
            actions::set_minimal_mode_command,
        ])
        .setup(|app| {
            create_main_window(app)?;

            #[cfg(desktop)]
            {
                if let Err(error) = hotkeys::register_hotkeys(&app.handle()) {
                    eprintln!("Failed to register hotkeys: {error}");
                }
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
