use crate::actions;
use crate::state::AppState;
use serde::Deserialize;
use std::collections::HashMap;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

pub type HotkeyConfig = HashMap<String, String>;

pub fn load_hotkeys() -> HotkeyConfig {
    #[derive(Deserialize)]
    struct File {
        #[serde(flatten)]
        entries: HotkeyConfig,
    }

    serde_json::from_str::<File>(include_str!("../hotkeys.json"))
        .map(|file| file.entries)
        .unwrap_or_default()
}

fn action_from_key(key: &str) -> Option<Action> {
    match key {
        "toggle_window" => Some(Action::ToggleWindow),
        "reload_discord" => Some(Action::ReloadDiscord),
        "toggle_minimal_ui" => Some(Action::ToggleMinimalUi),
        "toggle_member_list" => Some(Action::ToggleMemberList),
        "focus_quick_switcher" => Some(Action::FocusQuickSwitcher),
        "toggle_devtools" => Some(Action::ToggleDevtools),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub enum Action {
    ToggleWindow,
    ReloadDiscord,
    ToggleMinimalUi,
    ToggleMemberList,
    FocusQuickSwitcher,
    ToggleDevtools,
}

fn dispatch(app: &AppHandle, state: &AppState, action: Action) {
    match action {
        Action::ToggleWindow => actions::toggle_window(app),
        Action::ReloadDiscord => actions::reload_discord(app),
        Action::ToggleMinimalUi => actions::toggle_minimal_ui(app, state),
        Action::ToggleMemberList => actions::toggle_member_list(app),
        Action::FocusQuickSwitcher => actions::focus_quick_switcher(app),
        Action::ToggleDevtools => actions::toggle_devtools(app),
    }
}

pub fn register_hotkeys(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let state = app.state::<AppState>().inner().clone();
    let config = load_hotkeys();

    for (action_key, shortcut_str) in config {
        let Some(action) = action_from_key(&action_key) else {
            eprintln!("Unknown hotkey action: {action_key}");
            continue;
        };

        let shortcut: Shortcut = shortcut_str.parse()?;
        let app_handle = app.clone();
        let state = state.clone();

        app.global_shortcut().on_shortcut(shortcut, move |_, _, event| {
            if event.state == ShortcutState::Pressed {
                dispatch(&app_handle, &state, action);
            }
        })?;
    }

    Ok(())
}
