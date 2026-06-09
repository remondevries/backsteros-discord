use crate::discord::{eval_discord, WINDOW_LABEL};
use crate::state::AppState;
use tauri::{AppHandle, Manager, State};

pub fn set_minimal_mode(app: &AppHandle, state: &AppState, minimal: bool) {
    state.set_minimal(minimal);
    let mode = if minimal { "minimal" } else { "full" };
    eval_discord(
        app,
        &format!("window.__discordMinimal?.setMode?.('{mode}')"),
    );
}

pub fn toggle_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(WINDOW_LABEL) else {
        return;
    };

    match window.is_visible() {
        Ok(true) => {
            let _ = window.hide();
        }
        Ok(false) => {
            let _ = window.show();
            let _ = window.set_focus();
        }
        Err(_) => {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

pub fn reload_discord(app: &AppHandle) {
    eval_discord(app, "window.location.reload()");
}

pub fn toggle_minimal_ui(app: &AppHandle, state: &AppState) {
    set_minimal_mode(app, state, !state.is_minimal());
}

pub fn toggle_member_list(app: &AppHandle) {
    eval_discord(
        app,
        "window.__discordMinimal?.toggleMemberList?.()",
    );
}

pub fn focus_quick_switcher(app: &AppHandle) {
    eval_discord(
        app,
        "window.__discordMinimal?.focusQuickSwitcher?.()",
    );
}

pub fn toggle_devtools(app: &AppHandle) {
    let Some(window) = app.get_webview_window(WINDOW_LABEL) else {
        return;
    };

    if window.is_devtools_open() {
        let _ = window.close_devtools();
    } else {
        let _ = window.open_devtools();
    }
}

#[tauri::command]
pub fn get_minimal_mode(state: State<'_, AppState>) -> bool {
    state.is_minimal()
}

#[tauri::command]
pub fn set_minimal_mode_command(
    app: AppHandle,
    state: State<'_, AppState>,
    minimal: bool,
) {
    set_minimal_mode(&app, &state, minimal);
}
