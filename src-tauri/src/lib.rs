mod commands;
mod crypto;
mod db;

use db::Database;
use tauri::Manager;

#[tauri::command]
async fn close_splashscreen(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.show();
        let _ = main_win.set_focus();
    }
    if let Some(splash_win) = app.get_webview_window("splashscreen") {
        let _ = splash_win.close();
    }
    Ok(())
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

            // Safety fallback: if splashscreen is closed manually before main is shown, show main.
            if let Some(splash) = app.get_webview_window("splashscreen") {
                let app_handle = app.handle().clone();
                splash.on_window_event(move |event| {
                    if let tauri::WindowEvent::Destroyed = event {
                        if let Some(main) = app_handle.get_webview_window("main") {
                            if !main.is_visible().unwrap_or(false) {
                                let _ = main.show();
                                let _ = main.set_focus();
                            }
                        }
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            close_splashscreen,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::seasons::list_seasons,
            commands::seasons::create_season,
            commands::seasons::update_season_period,
            commands::seasons::delete_season,
            commands::baskets::list_basket_types,
            commands::baskets::upsert_basket_type,
            commands::baskets::delete_basket_type,
            commands::baskets::duplicate_baskets_from_season,
            commands::social_cases::list_social_cases,
            commands::social_cases::upsert_social_case,
            commands::social_cases::delete_social_case,
            commands::priority_tiers::list_priority_tiers,
            commands::priority_tiers::upsert_priority_tier,
            commands::priority_tiers::delete_priority_tier,
            commands::priority_tiers::reset_default_priority_tiers,
            commands::media::save_avatar,
            commands::media::get_avatar_base64,
            commands::media::delete_avatar,
            commands::media::scan_image_from_scanner,
            commands::families::list_families,
            commands::families::upsert_family,
            commands::families::deliver_family,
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
