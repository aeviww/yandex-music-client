use super::*;
use serde_json::{json, Value};

const SECTIONS: [&str; 6] = [
    "Мне нравится",
    "Плейлисты",
    "Альбомы",
    "Исполнители",
    "Дизлайки",
    "Закрепления",
];

impl App {
    pub(super) fn export_dialog(&mut self, ctx: &Context) {
        if !self.view.export_open {
            return;
        }
        let a = self.accent();
        let modal = Modal::new(Id::new("collection-export"))
            .frame(
                egui::Frame::new()
                    .fill(surface())
                    .corner_radius(16.)
                    .inner_margin(24),
            )
            .show(ctx, |ui| {
                ui.set_width(360.);
                label(ui, "Экспорт коллекции", 21., true, ink());
                ui.add_space(12.);
                ui.add_enabled_ui(!self.view.exporting, |ui| {
                    for (section, enabled) in SECTIONS.iter().zip(&mut self.prefs.export_sections) {
                        ui.horizontal(|ui| {
                            label(ui, *section, 14., false, ink());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                settings::switch(ui, enabled, a)
                            });
                        });
                        ui.add_space(6.);
                    }
                });
                if !self.view.export_status.is_empty() {
                    ui.label(&self.view.export_status);
                }
                ui.add_space(12.);
                ui.horizontal(|ui| {
                    if !self.view.exporting
                        && self.prefs.export_sections.contains(&true)
                        && btn(ui, "Сохранить JSON", 168., 38., a, accent_text(a), 14.).clicked()
                    {
                        self.export_collection();
                    }
                    if pill(ui, "Закрыть", false) {
                        self.view.export_open = false;
                    }
                });
            });
        if modal.should_close() {
            self.view.export_open = false;
        }
    }

    fn export_collection(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .set_file_name("mashiro-collection.json")
            .save_file()
        else {
            return;
        };
        self.save_prefs();
        self.view.exporting = true;
        self.view.export_status = "Экспортируем коллекцию…".into();
        let auth = self.auth_rev;
        let uid = self.uid;
        let api = self.api.clone();
        let sections = self.prefs.export_sections;
        let sync_pins = self.prefs.sync_pins;
        let mut data = json!({"format":"mashiro-collection","version":1,"uid":uid});
        if sections[5] {
            data["pins"] = json!({"catalog":self.prefs.catalog_pins.get(&uid),"tracks":self.view.track_pins.tracks});
        }
        self.task(
            async move {
                if sections[5] && sync_pins {
                    data["pins"]["tracks"] = json!(api.pinned_tracks(uid, None).await?);
                }
                if sections[0] {
                    let ids = api.liked_ids(uid).await?;
                    data["liked"] = json!({"ids":ids,"tracks":api.tracks_by_ids(&ids).await?});
                }
                if sections[1] {
                    let mut lists = api.playlists(uid).await?;
                    let liked = api
                        .get_result(&format!("/users/{uid}/likes/playlists"))
                        .await?;
                    for item in liked
                        .as_array()
                        .ok_or("Не удалось прочитать любимые плейлисты")?
                    {
                        let list = item.get("playlist").unwrap_or(item);
                        let owner = list
                            .pointer("/owner/uid")
                            .or_else(|| list.get("uid"))
                            .and_then(number)
                            .ok_or("Нет владельца плейлиста")?;
                        let kind = number(&list["kind"]).ok_or("Нет номера плейлиста")?;
                        if !lists
                            .iter()
                            .any(|p| p.owner_uid.unwrap_or(uid) == owner && p.kind == kind)
                        {
                            lists.push(PlaylistDto {
                                owner_uid: Some(owner),
                                kind,
                                title: list["title"].as_str().unwrap_or_default().into(),
                                track_count: list["trackCount"].as_i64().unwrap_or_default(),
                                cover_url: None,
                            });
                        }
                    }
                    let mut playlists = Vec::new();
                    for p in lists {
                        let owner = p.owner_uid.unwrap_or(uid);
                        let snapshot = api
                            .get_result(&format!("/users/{owner}/playlists/{}", p.kind))
                            .await
                            .map_err(|e| format!("{} · {e}", p.title))?;
                        let tracks = snapshot["tracks"]
                            .as_array()
                            .ok_or_else(|| format!("Нет списка треков «{}»", p.title))?;
                        let entries = tracks.iter().map(export_track).collect::<Vec<_>>();
                        playlists.push(json!({"playlist":p,"tracks":entries}));
                    }
                    data["playlists"] = Value::Array(playlists);
                }
                if sections[2] {
                    data["albums"] = json!(api.liked_albums(uid).await?);
                }
                if sections[3] {
                    data["artists"] = json!(api.liked_artists(uid).await?);
                }
                if sections[4] {
                    let ids = api.disliked_ids(uid).await?;
                    data["disliked"] = json!({"ids":ids,"tracks":api.tracks_by_ids(&ids).await?});
                }
                let dir = path.parent().ok_or("Нет папки для экспорта")?;
                let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
                serde_json::to_writer_pretty(&mut tmp, &data).map_err(|e| e.to_string())?;
                tmp.persist(&path).map_err(|e| e.to_string())?;
                Ok(format!("Сохранено в {}", path.display()))
            },
            move |app, result| {
                if app.auth_rev == auth {
                    app.view.exporting = false;
                    app.view.export_status =
                        result.unwrap_or_else(|e| format!("Ошибка экспорта · {e}"));
                }
            },
        );
    }
}

fn number(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str()?.parse().ok())
}

fn export_track(row: &Value) -> Value {
    let track = row
        .get("track")
        .and_then(|t| serde_json::from_value::<YTrack>(t.clone()).ok())
        .map(|t| map_track(&t));
    json!({"id":row.get("id").or_else(||row.pointer("/track/id")).map(val_to_id),"track":track})
}

#[test]
fn unavailable_track_keeps_id() {
    assert_eq!(export_track(&json!({"id":42,"track":null}))["id"], "42");
}
