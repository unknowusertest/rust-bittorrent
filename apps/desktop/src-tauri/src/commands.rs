use tauri::{AppHandle, State};

use crate::engine::{CloseBehavior, CreatedTorrent, EngineState, Snapshot};
use crate::i18n::Language;

fn error_text(error: anyhow::Error) -> String {
    format!("{error:#}")
}

#[tauri::command]
pub async fn get_snapshot(state: State<'_, EngineState>) -> Result<Snapshot, String> {
    Ok(state.snapshot())
}

#[tauri::command]
pub async fn add_torrent_file(
    state: State<'_, EngineState>,
    path: String,
    output_folder: Option<String>,
) -> Result<(), String> {
    state
        .add_torrent_file(&path, output_folder.as_deref())
        .await
        .map_err(error_text)
}

#[tauri::command]
pub async fn add_magnet(
    state: State<'_, EngineState>,
    uri: String,
    output_folder: Option<String>,
) -> Result<(), String> {
    state
        .add_magnet(&uri, output_folder.as_deref())
        .map_err(error_text)
}

#[tauri::command]
pub async fn add_external_download(
    state: State<'_, EngineState>,
    url: String,
    output_folder: Option<String>,
) -> Result<(), String> {
    state
        .add_external_download(&url, output_folder.as_deref())
        .map_err(error_text)
}

#[tauri::command]
pub async fn create_torrent(
    state: State<'_, EngineState>,
    source: String,
    output_path: String,
    trackers: Vec<String>,
) -> Result<CreatedTorrent, String> {
    state
        .create_torrent_from_path(&source, &output_path, trackers)
        .await
        .map_err(error_text)
}

#[tauri::command]
pub async fn pause_torrent(state: State<'_, EngineState>, id: String) -> Result<(), String> {
    state.pause_torrent(&id).await.map_err(error_text)
}

#[tauri::command]
pub async fn resume_torrent(state: State<'_, EngineState>, id: String) -> Result<(), String> {
    state.resume_torrent(&id).await.map_err(error_text)
}

#[tauri::command]
pub async fn remove_torrent(
    state: State<'_, EngineState>,
    id: String,
    delete_files: bool,
) -> Result<(), String> {
    state
        .remove_torrent(&id, delete_files)
        .await
        .map_err(error_text)
}

#[tauri::command]
pub async fn set_download_dir(state: State<'_, EngineState>, path: String) -> Result<(), String> {
    state.set_download_dir(&path).map_err(error_text)
}

#[tauri::command]
pub async fn change_torrent_path(
    state: State<'_, EngineState>,
    id: String,
    new_output_folder: String,
) -> Result<(), String> {
    state
        .change_torrent_path(&id, &new_output_folder)
        .await
        .map_err(error_text)
}

#[tauri::command]
pub async fn open_download_folder(path: String) -> Result<(), String> {
    let folder = std::path::PathBuf::from(path.trim());
    if path.trim().is_empty() || !folder.is_dir() {
        return Err(crate::i18n::tr(
            "Папка загрузки не найдена.",
            "The download folder was not found.",
        ));
    }
    #[cfg(target_os = "windows")]
    let spawned = std::process::Command::new("explorer.exe")
        .arg(&folder)
        .spawn();
    #[cfg(target_os = "macos")]
    let spawned = std::process::Command::new("open").arg(&folder).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let spawned = std::process::Command::new("xdg-open").arg(&folder).spawn();
    #[cfg(not(any(unix, windows)))]
    let spawned: std::io::Result<std::process::Child> = Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "opening folders is not supported on this platform",
    ));

    spawned.map(|_| ()).map_err(|error| {
        let message = error.to_string();
        crate::i18n::tr(
            &format!("не удалось открыть папку загрузки: {message}"),
            &format!("failed to open the download folder: {message}"),
        )
    })
}

#[tauri::command]
pub async fn set_torrent_category(
    state: State<'_, EngineState>,
    id: String,
    category_id: String,
) -> Result<(), String> {
    state
        .set_torrent_category(&id, &category_id)
        .map_err(error_text)
}

#[tauri::command]
pub async fn set_language(
    app: AppHandle,
    state: State<'_, EngineState>,
    language: String,
) -> Result<(), String> {
    let language = match language.as_str() {
        "ru" => Language::Russian,
        "en" => Language::English,
        _ => {
            return Err(crate::i18n::tr(
                "Неизвестный язык интерфейса.",
                "Unknown interface language.",
            ));
        }
    };
    state.set_language(language).map_err(error_text)?;
    crate::refresh_tray_menu(&app).map_err(|error| {
        crate::i18n::tr(
            &format!("не удалось обновить меню трея: {error}"),
            &format!("failed to update the tray menu: {error}"),
        )
    })
}

#[tauri::command]
pub async fn quit_app(state: State<'_, EngineState>, app: AppHandle) -> Result<(), String> {
    crate::request_quit(app, state.inner());
    Ok(())
}

#[tauri::command]
pub async fn resolve_close(
    action: String,
    remember: bool,
    window: tauri::WebviewWindow,
    state: State<'_, EngineState>,
    app: AppHandle,
) -> Result<(), String> {
    match action.as_str() {
        "cancel" => {
            state.clear_close_prompt();
            Ok(())
        }
        "tray" => {
            state
                .set_close_behavior(if remember {
                    CloseBehavior::Tray
                } else {
                    CloseBehavior::Ask
                })
                .map_err(error_text)?;
            state.clear_close_prompt();
            window.hide().map_err(|error| {
                format!(
                    "{}{error}",
                    crate::i18n::tr("не удалось скрыть окно: ", "failed to hide the window: ")
                )
            })
        }
        "quit" => {
            state
                .set_close_behavior(if remember {
                    CloseBehavior::Quit
                } else {
                    CloseBehavior::Ask
                })
                .map_err(error_text)?;
            state.clear_close_prompt();
            crate::request_quit(app, state.inner());
            Ok(())
        }
        _ => Err(crate::i18n::tr(
            "Неизвестное действие закрытия.",
            "Unknown close action.",
        )),
    }
}
