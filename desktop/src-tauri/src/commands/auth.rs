use tauri::State;

use crate::state::{AppState, Session};
use crate::yandex::{ProfileDto, Yandex};

const YM: &str = "yandex";
const GENIUS: &str = "genius";
const STORAGE_ERROR: &str = "Системное хранилище ключей недоступно";

fn entry(name: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new("mashiro.music", name).map_err(|_| STORAGE_ERROR.into())
}

fn save(name: &str, value: &str) -> Result<(), String> {
    let entry = entry(name)?;
    if value.is_empty() {
        return match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(STORAGE_ERROR.into()),
        };
    }
    entry
        .set_password(value)
        .map_err(|_| STORAGE_ERROR.to_owned())
}

fn migrate(name: &str, legacy: Option<String>) -> Result<Option<String>, String> {
    match entry(name)?.get_password() {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => {
            let value = legacy.filter(|v| !v.is_empty());
            if let Some(token) = &value {
                save(name, token)?;
            }
            Ok(value)
        }
        Err(_) => Err(STORAGE_ERROR.into()),
    }
}

#[tauri::command]
pub async fn auth_restore(
    legacy: Option<String>,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let mut credentials = state.credentials.lock().unwrap_or_else(|e| e.into_inner());
    *credentials = migrate(YM, legacy)?;
    Ok(credentials.is_some())
}

#[tauri::command]
pub async fn genius_restore(legacy: Option<String>) -> Result<Option<String>, String> {
    migrate(GENIUS, legacy)
}

#[tauri::command]
pub async fn genius_save(token: String) -> Result<(), String> {
    save(GENIUS, token.trim())
}

#[tauri::command]
pub async fn auth_login(token: String, state: State<'_, AppState>) -> Result<ProfileDto, String> {
    let (profile, uid) = Yandex::new(&token).account_status().await?;
    if uid <= 0 {
        return Err("Не удалось определить аккаунт".into());
    }
    let mut credentials = state.credentials.lock().unwrap_or_else(|e| e.into_inner());
    save(YM, &token)?;
    *credentials = Some(token.clone());
    state.set_session(Session { token, uid });
    Ok(profile)
}

#[tauri::command]
pub async fn auth_me(state: State<'_, AppState>) -> Result<ProfileDto, String> {
    let token = state
        .credentials
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .ok_or("Нет сохранённого входа")?;
    let (profile, uid) = Yandex::new(&token).account_status().await?;
    let credentials = state.credentials.lock().unwrap_or_else(|e| e.into_inner());
    if credentials.as_ref() != Some(&token) || uid <= 0 {
        return Err("Аккаунт изменился".into());
    }
    state.set_session(Session { token, uid });
    Ok(profile)
}

#[tauri::command]
pub async fn auth_logout(state: State<'_, AppState>) -> Result<(), String> {
    let mut credentials = state.credentials.lock().unwrap_or_else(|e| e.into_inner());
    save(YM, "")?;
    *credentials = None;
    state.clear();
    Ok(())
}

#[tauri::command]
pub async fn reset_profile(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    relay: State<'_, crate::together::relay::RelayState>,
    forget_seed: bool,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("Сброс доступен только в основном окне".into());
    }
    let index = super::local::index_path(&app)?;
    match std::fs::remove_file(index) {
        Ok(()) => (),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(_) => return Err("Не удалось удалить индекс музыки".into()),
    }
    save(GENIUS, "")?;
    auth_logout(state).await?;
    if forget_seed {
        relay.stop();
        crate::together::relay::keys::forget()?;
    }
    Ok(())
}
