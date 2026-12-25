use serde::Serialize;
use tauri::State;
use tauri_plugin_store::StoreExt;

use crate::timer::{Mode, TimerState};
use tauri::Emitter;

pub const DEFAULT_FOCUS: u64 = 25 * 60;
pub const DEFAULT_SHORT_BREAK: u64 = 5 * 60;
pub const DEFAULT_LONG_BREAK: u64 = 15 * 60;
pub const DEFAULT_LONG_BREAK_AFTER: u8 = 4;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SettingsData {
    pub focus: u64,
    pub short_break: u64,
    pub long_break: u64,
    pub long_break_after: u8,
}

#[tauri::command]
pub fn get_settings(app_handle: tauri::AppHandle) -> SettingsData {
    let mut settings = SettingsData {
        focus: DEFAULT_FOCUS,
        short_break: DEFAULT_SHORT_BREAK,
        long_break: DEFAULT_LONG_BREAK,
        long_break_after: DEFAULT_LONG_BREAK_AFTER,
    };

    if let Ok(store) = app_handle.store("settings.json") {
        if let Some(val) = store.get("focus").and_then(|v| v.as_u64()) {
            settings.focus = std::cmp::min(val, 3600);
        }
        if let Some(val) = store.get("shortBreak").and_then(|v| v.as_u64()) {
            settings.short_break = std::cmp::min(val, 3600);
        }
        if let Some(val) = store.get("longBreak").and_then(|v| v.as_u64()) {
            settings.long_break = std::cmp::min(val, 3600);
        }
        if let Some(val) = store.get("longBreakAfter").and_then(|v| v.as_u64()) {
            settings.long_break_after = std::cmp::min(val, 10) as u8;
        }
    }

    settings
}

pub fn load_timer_config(app_handle: &tauri::AppHandle) -> SettingsData {
    get_settings(app_handle.clone())
}

#[tauri::command]
pub fn reset_settings(app_handle: tauri::AppHandle, state: State<'_, TimerState>) -> SettingsData {
    let settings = SettingsData {
        focus: DEFAULT_FOCUS,
        short_break: DEFAULT_SHORT_BREAK,
        long_break: DEFAULT_LONG_BREAK,
        long_break_after: DEFAULT_LONG_BREAK_AFTER,
    };

    match app_handle.store("settings.json") {
        Ok(store) => {
            store.set("focus", settings.focus);
            store.set("shortBreak", settings.short_break);
            store.set("longBreak", settings.long_break);
            store.set("longBreakAfter", settings.long_break_after);

            let mut data = state.data.lock().unwrap_or_else(|e| e.into_inner());

            if !data.is_running {
                match data.mode {
                    Mode::Focus => {
                        data.time = settings.focus;
                        data.max_time = settings.focus;
                    }
                    Mode::Short => {
                        data.time = settings.short_break;
                        data.max_time = settings.short_break;
                    }
                    Mode::Long => {
                        data.time = settings.long_break;
                        data.max_time = settings.long_break;
                    }
                }
            }

            let _ = app_handle.emit("timer-state-changed", data.clone());

            settings
        }
        Err(err) => {
            eprintln!("{err:?}");

            get_settings(app_handle.clone())
        }
    }
}
