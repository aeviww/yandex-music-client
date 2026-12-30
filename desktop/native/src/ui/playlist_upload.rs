use super::*;
#[derive(Default)]
pub(crate) struct PlaylistUpload {
    pub(super) open: bool,
    kind: i64,
    path: std::path::PathBuf,
    busy: bool,
    message: String,
}
impl App {
    pub(super) fn pick_playlist_upload(&mut self, kind: i64) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Аудио", &["mp3", "flac", "m4a", "ogg", "wav", "aac"])
            .pick_file()
        {
            self.view.upload = PlaylistUpload {
                open: true,
                kind,
                path,
                ..Default::default()
            };
        }
    }
    pub(super) fn playlist_upload_dialog(&mut self, ctx: &Context) {
        if !self.view.upload.open {
            return;
        }
        let a = self.accent();
        let d = &mut self.view.upload;
        let mut send = false;
        let frame = egui::Frame::new()
            .fill(surface())
            .corner_radius(18.)
            .inner_margin(22)
            .stroke((1., divider()));
        let resp = Modal::new(Id::new("upload-track"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(420.);
                label(ui, "Загрузить трек", 20., true, ink());
                ui.add_space(10.);
                label(ui, &self.content.title, 14., true, ink_dim());
                ui.label(d.path.file_name().unwrap_or_default().to_string_lossy());
                ui.add_space(14.);
                if d.busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Загрузка и обработка в Яндекс Музыке…");
                    });
                    return;
                }
                if d.message.is_empty() {
                    ui.horizontal(|ui| {
                        send = btn(ui, "Загрузить", 134., 36., a, accent_text(a), 14.).clicked();
                        if pill(ui, "Отмена", false) {
                            d.open = false
                        }
                    });
                } else {
                    ui.label(&d.message);
                    ui.add_space(12.);
                    if pill(ui, "Закрыть", false) {
                        d.open = false
                    }
                }
            });
        if resp.should_close() && !d.busy {
            d.open = false;
            return;
        }
        if !send {
            return;
        }
        let uid = self.uid;
        let kind = d.kind;
        let key = (uid, kind);
        if self.page != Page::Playlist(uid, kind)
            || uid <= 0
            || !self.view.playlist_edits.insert(key)
        {
            d.message = "Дождись завершения изменений плейлиста".into();
            return;
        }
        d.busy = true;
        let api = self.api.clone();
        let auth = self.auth_rev;
        let path = d.path.clone();
        self.task(
            async move { api.upload_user_track(uid, kind, path).await },
            move |app, result| {
                if auth != app.auth_rev || uid != app.uid {
                    return;
                }
                app.view.playlist_edits.remove(&key);
                app.view.upload.busy = false;
                match result {
                    Err(e) => app.view.upload.message = e,
                    Ok(tracks) => {
                        app.view.upload.message = "Трек добавлен".into();
                        if let Some(p) = app
                            .playlists
                            .iter_mut()
                            .find(|p| p.owner_uid.unwrap_or(uid) == uid && p.kind == kind)
                        {
                            p.track_count = tracks.len() as i64;
                        }
                        app.view.catalog_cache.save_playlist_index(&app.playlists);
                        app.view.catalog_cache.save_playlist(key, &tracks);
                        if app.page == Page::Playlist(uid, kind) {
                            app.rev += 1;
                            app.view.refreshing_catalog = false;
                            app.content.tracks = tracks;
                        }
                    }
                }
            },
        );
    }
}
