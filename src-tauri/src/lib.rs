mod commands;
mod crypto;
mod db;

use db::Database;
use tauri::Manager;

#[tauri::command]
fn close_splashscreen(app: tauri::AppHandle) {
    if let Some(splash) = app.get_webview_window("splash") {
        let _ = splash.close();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("تعذر تحديد مجلد بيانات التطبيق: {e}"))?;
            let database = Database::init(&app_data_dir)?;
            app.manage(database);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            close_splashscreen,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::seasons::list_seasons,
            commands::seasons::create_season,
            commands::seasons::delete_season,
            commands::social_cases::list_social_cases,
            commands::social_cases::upsert_social_case,
            commands::social_cases::delete_social_case,
            commands::media::save_avatar,
            commands::media::get_avatar_base64,
            commands::media::delete_avatar,
            commands::families::list_families,
            commands::families::upsert_family,
            commands::families::delete_family,
            commands::families::bulk_update_status,
            commands::families::bulk_import_families,
            commands::families::check_serial_gaps,
            commands::families::renumber_serials,
            commands::backup::export_backup_bytes,
            commands::backup::import_backup_bytes,
            commands::backup::restore_safety_backup,
            commands::backup::factory_reset,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
