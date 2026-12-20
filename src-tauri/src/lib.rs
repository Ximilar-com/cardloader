mod backup;
mod chat;
mod commands;
mod crop;
mod db;
mod ebay;
mod error;
mod export;
mod i18n;
mod imaging;
mod llm;
mod local;
mod market;
mod mcp;
mod model;
mod pairing;
mod runner;
mod settings;
mod source;
mod sync;
mod update;
mod ximilar;

use std::sync::Arc;

use tauri::{AppHandle, Manager};

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// `cardloader mcp`: relays an AI agent's stdio to the running app's MCP server (see `mcp::bridge`).
pub fn mcp_bridge() -> i32 {
    mcp::bridge::run()
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "cardloader_lib=info".into()),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let config_dir = app.path().app_config_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            // A backup the user asked to bring back replaces what is here before anything is opened. One that
            // can't be put in place now is tried again at the next start.
            match backup::finish(&data_dir, &config_dir.join("settings.json")) {
                Ok(true) => tracing::info!("the backup was restored"),
                Ok(false) => {}
                Err(e) => tracing::error!("the backup couldn't be restored: {e}"),
            }
            let db = db::Db::open(&data_dir.join("cardloader.db"))?;
            db.recover_interrupted()?;
            let settings = Arc::new(settings::SettingsStore::load(
                config_dir.join("settings.json"),
            ));
            // The title bar opens in the look the user chose, not in the computer's first.
            commands::show_theme(app.handle(), &settings.get().theme);
            let handle = app.handle().clone();
            let runner = runner::Runner::new(
                Some(handle.clone()),
                Arc::new(handle),
                db.clone(),
                settings.clone(),
                data_dir,
            );
            let events = app.handle().clone();
            runner.local.on_change(move |status| {
                use tauri::Emitter;
                let _ = events.emit("model-updated", status);
            });
            let state = AppState {
                db,
                settings,
                runner,
            };
            // Listings prepared by an older version: from now on a change made here shows on them.
            if let Err(e) = state.baseline_listings() {
                tracing::warn!("eBay listings without a fingerprint stay so: {e}");
            }
            let mcp = mcp::McpServer::new(state.clone(), config_dir);
            let told = app.handle().clone();
            let chats = chat::Chats::new(state.clone(), move |chat| {
                use tauri::Emitter;
                let _ = told.emit(chat::EVENT_CHAT, chat);
            });
            app.manage(chats);
            app.manage(state);
            app.manage(mcp.clone());
            app.manage(update::Updates::default());
            tauri::async_runtime::spawn(async move { mcp.apply().await });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::set_token,
            commands::test_connection,
            commands::set_llm_key,
            commands::llm_models,
            commands::mcp_status,
            commands::claude_desktop_status,
            commands::add_to_claude_desktop,
            commands::regenerate_mcp_token,
            commands::list_sessions,
            commands::dashboard_activity,
            commands::get_session,
            commands::create_session,
            commands::update_session,
            commands::delete_session,
            commands::rename_session,
            commands::session_folder,
            commands::crops_folder,
            commands::find_ebay_listings,
            commands::keep_ebay_listings,
            commands::export_csv,
            commands::preview_csv,
            commands::import_csv,
            commands::run_session,
            commands::pause_session,
            commands::stop_session,
            commands::retry_items,
            commands::add_to_cards,
            commands::sync_session,
            commands::list_items,
            commands::get_item,
            commands::select_match,
            commands::search_cards,
            commands::get_inventory,
            commands::export_backup,
            commands::inspect_backup,
            commands::import_backup,
            commands::delete_all_data,
            commands::list_chats,
            commands::get_chat,
            commands::send_chat,
            commands::answer_chat,
            commands::stop_chat,
            commands::delete_chat,
            commands::set_chat_mode,
            commands::restart_app,
            commands::group_items,
            commands::create_group,
            commands::edit_group,
            commands::delete_group,
            commands::save_card_columns,
            commands::sell_items,
            commands::restock_items,
            commands::pick_items,
            commands::print_page,
            commands::save_card_views,
            commands::update_item,
            commands::preview_titles,
            commands::edit_items,
            commands::turn_items,
            commands::review_items,
            commands::turn_item,
            commands::delete_items,
            commands::list_models,
            commands::download_model,
            commands::cancel_model_download,
            commands::local_devices,
            commands::delete_model,
            commands::compare_local,
            commands::cancel_compare,
            commands::count_images,
            commands::app_info,
            commands::check_update,
            commands::install_update,
            commands::scanner_support,
            commands::list_scanners,
            commands::scanner_driver_settings,
            commands::list_remote_sessions,
            commands::rename_remote_session,
            commands::delete_remote_session,
            commands::get_remote_session,
            commands::list_remote_items,
            commands::set_ebay_cert,
            commands::ebay_connect,
            commands::ebay_connect_with,
            commands::ebay_disconnect,
            commands::ebay_setup,
            commands::ebay_opt_in,
            commands::ebay_create_location,
            commands::ebay_preview,
            commands::ebay_preview_cards,
            commands::ebay_create_drafts,
            commands::ebay_publish,
            commands::ebay_refresh,
            commands::ebay_remove,
            commands::ebay_jobs,
            commands::plan_listings,
            commands::ebay_update,
            commands::ebay_cancel,
            commands::ebay_job,
            commands::ebay_listing_url,
            commands::save_column_widths,
            commands::preview_description,
            commands::set_imgbb_key,
            commands::export_preview,
            commands::export_tcgplayer,
            commands::export_whatnot,
            commands::export_shopify,
            commands::cancel_export,
        ])
        .build(tauri::generate_context!())
        .expect("error while building cardloader")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                before_exit(app);
            }
        });
}

/// Stops the runs (their cards in flight go back to the queue on the next launch) and the Chat page's answers, and
/// removes the MCP endpoint.
fn before_exit(app: &AppHandle) {
    app.state::<AppState>().runner.stop_all();
    app.state::<Arc<chat::Chats>>().stop_all();
    app.state::<Arc<mcp::McpServer>>().forget_endpoint();
}
