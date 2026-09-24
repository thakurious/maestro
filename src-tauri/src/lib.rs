mod commands;
mod db;
mod fs_ops;
mod git;
mod git_remote;
mod lsp;
mod models;
mod process_ext;
mod processes;
mod relay;
mod search;
mod state;
mod terminal;
mod watcher;

use state::AppState;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::Manager;

fn make_app_state(conn: rusqlite::Connection) -> AppState {
    AppState {
        db: Mutex::new(conn),
        hook_runs: Mutex::new(HashMap::new()),
        clone_runs: Mutex::new(HashMap::new()),
        watchers: Mutex::new(HashMap::new()),
        lsp_status_cache: Mutex::new(HashMap::new()),
        lsp_servers: Mutex::new(HashMap::new()),
        terminals: Mutex::new(HashMap::new()),
        search_cancel_flags: Mutex::new(HashMap::new()),
    }
}

/** Rust panics don't go through `log::error!` on their own — this makes
 * sure one lands in the same on-disk log file `tauri-plugin-log` writes
 * to (`app.log_dir()`) before the default hook prints to stderr, which is
 * invisible once the app is launched from a `.desktop` entry / Dock icon
 * rather than a terminal. Installed once, at startup, ahead of anything
 * that could panic. `panic = "abort"` in the release profile means this
 * is often the *only* record a release-build crash leaves behind. */
fn install_panic_log_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("panic: {info}");
        default_hook(info);
    }));
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    install_panic_log_hook();
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }
        }));
    }

    builder
        .plugin(
            tauri_plugin_log::Builder::new()
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::LogDir { file_name: None },
                ))
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Stdout,
                ))
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            #[cfg(target_os = "linux")]
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                // Linux has no installer-owned URI registration step for
                // AppImages. Register the static `maestro` scheme against
                // the stable AppImage path on startup so the browser
                // callback reaches this (or the single) running instance.
                app.deep_link().register_all()?;
            }
            let app_data_dir = app.path().app_data_dir()?;
            let conn = db::open(&app_data_dir)?;
            app.manage(make_app_state(conn));
            // Starts off; `relay::restore_persisted` below brings it back
            // up if the Settings "Enable Remote Access" toggle was last
            // left on (`relay::mod.rs`'s `RELAY_ENABLED_SETTING_KEY`) —
            // without it, a device paired earlier would silently lose its
            // connection on every desktop restart, not just when the user
            // actually meant to turn remote access off. A fresh install
            // has no stored value and stays off.
            app.manage(relay::RelayState::default());
            let relay_app = app.handle().clone();
            tauri::async_runtime::spawn(relay::restore_persisted(relay_app));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::projects::list_projects,
            commands::projects::pick_project_folder,
            commands::projects::add_project,
            commands::projects::clone_project,
            commands::projects::cancel_project_clone,
            commands::projects::remove_project,
            commands::projects::rename_project,
            commands::worktrees::list_worktrees,
            commands::worktrees::list_project_branches,
            commands::worktrees::create_worktree,
            commands::worktrees::remove_worktree,
            commands::worktrees::touch_worktree,
            commands::hooks::get_hook_config,
            commands::hooks::set_hook_config,
            commands::hooks::get_global_hook_config,
            commands::hooks::set_global_hook_config,
            commands::hooks::run_worktree_hook,
            commands::hooks::cancel_worktree_hook,
            commands::worktree_settings::get_worktree_settings,
            commands::worktree_settings::set_worktree_settings,
            commands::worktree_settings::get_global_worktree_settings,
            commands::worktree_settings::set_global_worktree_settings,
            commands::files::list_dir,
            commands::files::read_file,
            commands::files::write_file,
            commands::files::create_entry,
            commands::files::rename_entry,
            commands::files::delete_entry,
            commands::files::get_status_map,
            commands::git::get_working_status,
            commands::git::stage_paths,
            commands::git::stage_all,
            commands::git::unstage_paths,
            commands::git::unstage_all,
            commands::git::stage_hunk,
            commands::git::discard_change,
            commands::git::discard_paths,
            commands::git::commit_changes,
            commands::git::push_changes,
            commands::git::pull_changes,
            commands::git::fetch_remote,
            commands::git::get_diff_content,
            commands::git::get_blame,
            commands::git::get_commit_log,
            commands::git::get_commit_files,
            commands::git::get_conflict_content,
            commands::git::resolve_conflict,
            commands::git::list_stashes,
            commands::git::create_stash,
            commands::git::apply_stash,
            commands::git::drop_stash,
            commands::git::get_stash_files,
            commands::git::checkout_branch,
            commands::git::create_branch,
            commands::git::delete_branch,
            commands::search::list_files,
            commands::search::search_in_files,
            commands::search::cancel_search,
            commands::search::replace_in_files,
            commands::search::preview_replace_lines,
            watcher::start_worktree_watcher,
            watcher::watch_worktree_directory,
            watcher::stop_worktree_watcher,
            commands::updates::list_releases,
            commands::updates::revert_to_version,
            commands::lsp::get_global_lsp_settings,
            commands::lsp::set_global_lsp_settings,
            commands::lsp::get_project_lsp_settings,
            commands::lsp::set_project_lsp_settings,
            commands::lsp::is_lsp_enabled_for_worktree,
            commands::lsp::detect_lsp_server,
            commands::lsp::detect_all_lsp_servers,
            commands::lsp::set_lsp_binary_path,
            commands::lsp::get_typescript_sdk_path,
            commands::lsp::set_typescript_sdk_path,
            commands::lsp::start_lsp_server,
            commands::lsp::send_lsp_message,
            commands::lsp::send_lsp_messages,
            commands::lsp::stop_lsp_server,
            commands::lsp::list_running_lsp_servers,
            processes::list_managed_processes,
            processes::kill_managed_process,
            relay::set_relay_enabled,
            relay::check_funnel,
            relay::relay_status,
            relay::pairing::create_pairing_code,
            relay::devices::list_paired_devices,
            relay::devices::revoke_device,
            relay::devices::delete_device,
            relay::devices::set_device_access,
            relay::devices::rename_device,
            terminal::spawn_terminal,
            terminal::write_terminal,
            terminal::resize_terminal,
            terminal::kill_terminal,
            terminal::load_terminal_history,
            terminal::prune_terminal_history,
            terminal::open_system_terminal,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            // Terminal child processes are only reliably killed by
            // `kill_on_drop`/explicit `.kill()` calls we make ourselves —
            // this is the one place that fires on every quit path
            // (titlebar close, OS close, Cmd/Ctrl+Q), so it's the last
            // chance to sweep anything still running before the process
            // tree would otherwise be orphaned (docs/CHECKLIST.md).
            if let tauri::RunEvent::ExitRequested { .. } = event {
                let state = app_handle.state::<AppState>();
                // Persist each live terminal's scrollback before the sweep
                // below reaps its shell — that transcript is what lets a
                // restored tab come back with its contents rather than
                // blank.
                terminal::persist_all(app_handle, &state);
                terminal::kill_all(&state);
                lsp::kill_all(&state);
            }
        });
}
