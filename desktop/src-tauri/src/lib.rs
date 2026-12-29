mod commands;
mod files;
mod genius;
mod hotkeys;
mod lyrics;
mod mini;
mod oauth;
mod presence;
mod proxy;
mod network;
mod state;
mod together;
mod tray;
mod yandex;

use presence::DiscordState;
use state::AppState;
use tauri::Manager;

#[cfg(windows)]
fn set_app_user_model_id() {
    use windows::core::HSTRING;
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(&HSTRING::from("app.mashiro.desktop"));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(windows)]
    set_app_user_model_id();

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .register_asynchronous_uri_scheme_protocol(proxy::SCHEME, |_app, request, responder| {
            proxy::handle(request, responder);
        })
        .register_asynchronous_uri_scheme_protocol("mshimage", |_app, request, responder| {
            proxy::image(request, responder);
        })
        .manage(AppState::default())
        .manage(DiscordState::default())
        .manage(commands::StatsState::default())
        .manage(together::TogetherState::default())
        .manage(together::relay::RelayState::default())
        .setup(|app| {
            network::init(app.handle());
            for (_, window) in app.webview_windows() {
                if let Ok(icon) =
                    tauri::image::Image::from_bytes(include_bytes!("../icons/256x256.png"))
                {
                    let _ = window.set_icon(icon);
                }
            }
            tray::build(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" && tray::close_to_tray() {
                    api.prevent_close();
                    tray::hide(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            network::select_audio, network::configure_network, network::network_reply, network::network_access, network::check_server,
            commands::prefetch_stream,
            commands::clear_stream_cache,
            commands::local_library,
            commands::local_audio,
            commands::auth_restore,
            commands::genius_restore,
            commands::genius_save,
            commands::auth_login,
            commands::auth_me,
            commands::auth_logout,
            commands::open_developer_tools,
            commands::reset_profile,
            commands::restart_client,
            oauth::oauth_device_start,
            oauth::oauth_cancel,
            commands::get_wave,
            commands::get_wheel,
            commands::music_section,
            commands::set_music_pin,
            commands::device_queue,
            commands::pinned_tracks,
            commands::get_artist,
            commands::get_artist_tracks,
            commands::get_artist_concerts,
            commands::get_concert,
            commands::get_concerts_feed,
            commands::get_concert_locations,
            commands::get_album,
            commands::get_trailer,
            commands::get_new_releases,
            commands::get_neuro_items,
            commands::get_neuro_stream,
            commands::wave_feedback,
            commands::search_tracks,
            commands::get_liked_tracks,
            commands::get_liked_ids,
            commands::get_disliked_ids,
            commands::set_like,
            commands::set_dislike,
            commands::get_stations,
            commands::station_info,
            commands::set_station_settings,
            commands::get_playlists,
            commands::get_playlist_tracks,
            commands::playlist_memberships,
            commands::playlist_add_track,
            commands::playlist_add_tracks,
            commands::playlist_remove_track,
            commands::playlist_move_track,
            commands::playlist_create,
            commands::playlist_rename,
            commands::playlist_set_visibility,
            commands::playlist_delete,
            commands::playlist_clear,
            commands::playlist_recommendations,
            commands::search_suggest,
            commands::get_similar_tracks,
            commands::get_track,
            commands::get_track_info,
            commands::get_stream,
            commands::get_lyrics,
            commands::download_track,
            commands::download_image,
            commands::share_track,
            commands::ai_check_artists,
            commands::ai_check_tracks,
            commands::default_download_dir,
            commands::find_local_track,
            commands::remove_local_track,
            commands::downloads_info,
            commands::stats_load,
            commands::stats_upsert_event,
            commands::stats_import_batch,
            commands::stats_export_json,
            commands::stats_clear,
            genius::genius_check,
            genius::lines::search_lyric_line,
            genius::genius_search,
            genius::genius_search_people,
            genius::genius_song,
            genius::genius_lookup,
            genius::genius_artist,
            genius::genius_clear_cache,
            commands::lrclib_lookup,
            commands::extra_lyrics,
            commands::lrclib_clear_cache,
            presence::validate_discord_app,
            presence::update_discord_presence,
            presence::clear_discord_presence,
            presence::discord_presence_status,
            presence::reconnect_discord_presence,
            tray::set_close_to_tray,
            tray::set_tray_tooltip,
            tray::hide_to_tray,
            tray::show_from_tray,
            tray::quit_app,
            hotkeys::set_global_hotkeys,
            hotkeys::clear_global_hotkeys,
            mini::enter_mini_player,
            mini::resize_mini_player,
            mini::exit_mini_player,
            together::commands::together_host,
            together::commands::together_join,
            together::commands::together_leave,
            together::commands::together_send,
            together::commands::together_status,
            together::commands::together_peer_address,
            together::commands::together_log_path,
            together::relay::media::together_media_upload,
            together::relay::media::together_media_download,
            together::relay::commands::together_relay_create,
            together::relay::commands::together_relay_join,
            together::relay::commands::together_relay_leave,
            together::relay::commands::together_relay_send,
            together::relay::commands::together_relay_handoff,
            together::relay::commands::together_relay_status,
            together::relay::commands::together_relay_seed_exists,
            together::relay::commands::together_relay_seed_show,
            together::relay::commands::together_relay_seed_set,
            together::relay::commands::together_relay_seed_new,
            together::relay::commands::together_relay_seed_forget,
            together::relay::commands::together_relay_identity,
            together::relay::commands::together_relay_invite,
            commands::list_system_fonts,
            files::export_text_file,
            files::read_text_file,
            files::open_external,
        ])
        .run(tauri::generate_context!())
        .expect("error while running mashiro");
}
