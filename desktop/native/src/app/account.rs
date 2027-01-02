//! Account login, session loading and logout.
use super::*;

impl App {
    pub(crate) fn offline(&mut self) {
        self.cancel();
        self.login = false;
        self.name = "Локально".into();
        self.load(Page::Local, "Локальная музыка");
        self.restore_playback_session();
        if !self.prefs.folder.is_empty() {
            self.scan(self.prefs.folder.clone())
        }
    }
    pub(crate) fn cancel(&mut self) {
        oauth::oauth_cancel();
        self.view.catalog_cache = Default::default();
        self.view.playlist_edits.clear();
        self.view.track_edit = None;
        self.view.pending_tracks.clear();
        self.view.pending_actions.clear();
        self.view.creating = false;
        self.view.rating_pending.clear();
        self.view.rating_queued.clear();
        self.view.rating_rows.clear();
        self.view.favourites = Default::default();
        self.view.wheel = Default::default();
        self.view.wave_recent.clear();
        self.player.wave_feedback = None;
        self.disliked.clear();
        self.auth_rev += 1;
        self.social.offer_link = false;
        self.busy = false;
        self.code.clear();
        self.token.clear();
        self.error.clear();
    }
    pub(crate) fn device(&mut self) {
        self.cancel();
        self.busy = true;
        let rev = self.auth_rev;
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        self.task(
            oauth::oauth_device_start(move |d| {
                let _ = tx.send(Box::new(move |a| {
                    if rev == a.auth_rev {
                        a.code = d.user_code;
                        let _ = webbrowser::open("https://oauth.yandex.ru/device");
                    }
                }));
                ctx.request_repaint();
            }),
            move |a, r| {
                if rev == a.auth_rev {
                    match r {
                        Ok(t) => a.authenticate(t, true),
                        Err(e) => {
                            a.cancel();
                            a.error = e;
                        }
                    }
                }
            },
        );
    }
    pub(crate) fn authenticate(&mut self, t: String, save: bool) {
        self.cancel();
        self.busy = true;
        let rev = self.auth_rev;
        let api = Arc::new(Yandex::new(t.trim()));
        self.task(
            async move {
                let (p, id) = api.account_status().await?;
                Ok((p, id, api))
            },
            move |a, r| {
                if rev != a.auth_rev {
                    return;
                }
                a.busy = false;
                match r {
                    Err(e) => {
                        a.error = if e == "AUTH_REJECTED" {
                            "Токен недействителен".into()
                        } else {
                            e
                        }
                    }
                    Ok((p, id, api)) => {
                        a.api = api.clone();
                        a.uid = id;
                        if let Some(root) =
                            prefs_path().as_deref().and_then(std::path::Path::parent)
                        {
                            a.view.catalog_cache =
                                catalog_cache::CatalogCache::for_account(root, id);
                        }
                        a.playlists = a.view.catalog_cache.playlist_index().unwrap_or_default();
                        a.avatar = p.avatar_url;
                        if id > 0 && a.avatar.is_none() {
                            let yandex = api.clone();
                            a.task(async move { Ok(yandex.account_avatar(id).await) }, move |app, result| {
                                if app.auth_rev == rev {
                                    if let Ok(Some(url)) = result {
                                        app.avatar = Some(url);
                                    }
                                }
                            });
                        }
                        a.name = p.display_name.or(p.login).unwrap_or_default();
                        a.login = false;
                        a.manual = false;
                        a.back.clear();
                        a.load_track_pins();
                        a.load_favourite_artists();
                        if a.prefs.censor {
                            a.refresh_censor_catalog();
                        }
                        a.load(Page::Home, "Главное");
                        a.social.offer_link = save && a.social_consent().is_some_and(|c| c.answered && !c.account);
                        if !a.prefs.folder.is_empty() {
                            a.scan(a.prefs.folder.clone());
                        }
                        if save
                            && key()
                                .and_then(|k| k.set_password(t.trim()).map_err(|e| e.to_string()))
                                .is_err()
                        {
                            a.error = "Не удалось сохранить вход в системном хранилище".into();
                        }
                        let y = api.clone();
                        a.task(async move { y.playlists(id).await }, move |a, r| {
                            if a.auth_rev == rev {
                                match r {
                                    Ok(lists) => {
                                        a.warm_artwork(lists.iter().filter_map(|p| p.cover_url.clone()), 64);
                                        if a.playlists != lists {
                                            a.view.catalog_cache.save_playlist_index(&lists);
                                            a.playlists = lists;
                                        }
                                    }
                                    Err(e) => a.error = e,
                                }
                            }
                        });
                        let y = api.clone();
                        let rating_rev = a.rating_rev;
                        a.task(async move { y.disliked_ids(id).await }, move |a, r| {
                            if a.auth_rev == rev && a.rating_rev == rating_rev {
                                if let Ok(ids) = r {
                                    a.disliked = ids.into_iter().map(|id| music::rating_key(&id).to_owned()).collect();
                                }
                            }
                            if a.auth_rev == rev {
                                a.restore_playback_session();
                            }
                        });
                        a.task(async move { api.liked_ids(id).await }, move |a, r| {
                            if a.auth_rev == rev && a.rating_rev == rating_rev {
                                match r {
                                    Ok(v) => a.liked = v.into_iter().collect(),
                                    Err(e) => a.error = e,
                                }
                            }
                        });
                    }
                }
            },
        );
    }
    pub(crate) fn logout(&mut self) {
        self.close_catalog_preview();
        if self.uid != 0 {
            // The site must not be offered the account that is signing out.
            self.web_login = None;
            match key().and_then(|k| match k.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(e) => Err(e.to_string()),
            }) {
                Err(e) => {
                    self.error = e;
                    return;
                }
                Ok(()) => {}
            }
        }
        self.capture_playback_session();
        self.save_prefs();
        self.leave_together();
        self.cancel();
        self.rev += 1;
        self.player = Player {
            serial: self.player.serial + 1,
            ..Default::default()
        };
        self.api = Arc::new(Yandex::new(""));
        self.uid = 0;
        self.name.clear();
        self.avatar = None;
        self.login = true;
        self.playlists.clear();
        self.view = View {
            station: "user:onyourwave".into(),
            stations: vec![("user:onyourwave".into(), "Моя волна".into())],
            ..Default::default()
        };
        self.liked.clear();
        self.content = Content::default();
        self.back.clear();
        self.query.clear();
        self.new_list.clear();
        self.images.clear();
        self.page = Page::Home;
    }
}
