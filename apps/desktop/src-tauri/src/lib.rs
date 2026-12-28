mod commands;
mod engine;
mod file_association;
mod i18n;

use engine::{CloseBehavior, EngineState};
use i18n::tr;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

struct TrayHandle(#[allow(dead_code)] tauri::tray::TrayIcon);

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub(crate) fn request_quit(app: AppHandle, state: &EngineState) {
    if !state.begin_shutdown() {
        return;
    }

    let state = state.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = state.shutdown().await {
            eprintln!("rusttorrentclient: ошибка завершения: {error:#}");
        }
        app.exit(0);
    });
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_tray_menu(app)?;

    let tray = TrayIconBuilder::with_id("main-tray")
        .tooltip("rusttorrentclient")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray-show" => show_main_window(app),
            "tray-quit" => {
                let state = app.state::<EngineState>();
                request_quit(app.clone(), state.inner());
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .icon(tauri::image::Image::new_owned(
            include_bytes!("../icons/tray-32.rgba").to_vec(),
            32,
            32,
        ))
        .build(app)?;
    app.manage(TrayHandle(tray));
    Ok(())
}

fn build_tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let show_item = MenuItem::with_id(
        app,
        "tray-show",
        tr("Развернуть", "Restore"),
        true,
        None::<&str>,
    )?;
    let quit_item =
        MenuItem::with_id(app, "tray-quit", tr("Закрыть", "Close"), true, None::<&str>)?;
    Menu::with_items(app, &[&show_item, &quit_item])
}

pub(crate) fn refresh_tray_menu(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_tray_menu(app)?;
    if let Some(tray) = app.tray_by_id("main-tray") {
        tray.set_menu(Some(menu))?;
    }
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = engine::portable_data_dir();
            std::fs::create_dir_all(&data_dir).map_err(|error| {
                format!(
                    "Не удалось создать папку данных {}: {error}",
                    data_dir.display()
                )
            })?;
            file_association::ensure_torrent_file_icon(&data_dir);

            let state = tauri::async_runtime::block_on(EngineState::initialize())
                .map_err(|error| format!("Не удалось запустить движок: {error:#}"))?;
            app.manage(state);

            let webview_dir = data_dir.join("webview2");
            std::fs::create_dir_all(&webview_dir).map_err(|error| {
                format!(
                    "Не удалось создать папку WebView2 {}: {error}",
                    webview_dir.display()
                )
            })?;

            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("rusttorrentclient")
                .inner_size(1240.0, 760.0)
                .min_inner_size(760.0, 560.0)
                .resizable(true)
                .center()
                .data_directory(webview_dir)
                .build()
                .map_err(|error| format!("Не удалось создать окно: {error}"))?;

            let tray_handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(600));
                let tray_app = tray_handle.clone();
                if let Err(error) = tray_handle.run_on_main_thread(move || {
                    if let Err(error) = setup_tray(&tray_app) {
                        eprintln!("rusttorrentclient: не удалось создать иконку трея: {error}");
                    }
                }) {
                    eprintln!("rusttorrentclient: не удалось запланировать создание трея: {error}");
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.label() == "main"
            {
                let state = window.state::<EngineState>();
                if state.is_shutting_down() {
                    api.prevent_close();
                    return;
                }

                match state.close_behavior() {
                    CloseBehavior::Tray => {
                        api.prevent_close();
                        if let Err(error) = window.hide() {
                            eprintln!("rusttorrentclient: не удалось скрыть окно в трей: {error}");
                        }
                    }
                    CloseBehavior::Quit => {
                        api.prevent_close();
                        request_quit(window.app_handle().clone(), state.inner());
                    }
                    CloseBehavior::Ask => {
                        api.prevent_close();
                        if state.begin_close_prompt()
                            && let Err(error) = window.emit("close-requested", ())
                        {
                            eprintln!(
                                "rusttorrentclient: не удалось показать вопрос закрытия: {error}"
                            );
                            state.clear_close_prompt();
                        }
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::add_torrent_file,
            commands::add_magnet,
            commands::add_external_download,
            commands::create_torrent,
            commands::pause_torrent,
            commands::resume_torrent,
            commands::remove_torrent,
            commands::set_download_dir,
            commands::change_torrent_path,
            commands::open_download_folder,
            commands::set_torrent_category,
            commands::set_language,
            commands::quit_app,
            commands::resolve_close,
        ])
        .run(tauri::generate_context!())
        .expect("error while running rusttorrentclient");
}
