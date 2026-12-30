use super::*;

impl App {
    pub(crate) fn is_disliked(&self, id: &str) -> bool {
        self.disliked.contains(rating_key(id))
    }

    pub fn rate(&mut self, id: String, dislike: bool) {
        self.rate_track(id, dislike, false, false);
    }

    pub(crate) fn dislike_current(&mut self) {
        if let Some(id) = self.current().map(|track| track.id.clone()) {
            self.rate_track(id, true, true, false);
        }
    }

    fn rate_track(&mut self, id: String, dislike: bool, advance: bool, ensure: bool) {
        if self.uid == 0 || id.is_empty() || id.starts_with("local:") || id.starts_with("neuro:") {
            return;
        }
        if !self.view.rating_pending.insert(rating_key(&id).to_owned()) {
            return;
        }
        let pending_id = rating_key(&id).to_owned();
        let uid = self.uid;
        let api = self.api.clone();
        let previous: Vec<_> = self
            .liked
            .iter()
            .filter(|entry| rating_key(entry) == pending_id)
            .cloned()
            .collect();
        let was_disliked = self.is_disliked(&id);
        let remove = !ensure
            && if dislike {
                was_disliked
            } else {
                !previous.is_empty()
            };
        let serial = self.player.serial;
        let wave = if advance {
            self.player.wave.clone().map(|session| {
                (
                    self.player.station.clone(),
                    session,
                    self.player.wave_batches.get(&id).cloned(),
                )
            })
        } else {
            None
        };
        let rev = self.auth_rev;
        self.rating_rev += 1;
        apply_rating(&mut self.liked, &mut self.disliked, &id, dislike, remove);
        if self.page == Page::Library {
            self.content
                .library
                .set_track_liked(&id, !remove && !dislike);
        }
        let page = self.page.clone();
        let removed = if (page == Page::Liked && (remove || dislike))
            || (page == Page::Disliked && (remove || !dislike))
        {
            self.content
                .tracks
                .iter()
                .position(|t| rating_key(&t.id) == pending_id)
                .map(|index| (index, self.content.tracks.remove(index)))
        } else {
            None
        };
        let undo_id = id.clone();
        let message = match (dislike, remove) {
            (false, false) => "Лайк поставлен",
            (false, true) => "Лайк снят",
            (true, false) => "Дизлайк поставлен",
            (true, true) => "Дизлайк снят",
        };
        self.mutation(
            message,
            move |app| {
                let key = rating_key(&undo_id);
                app.view.rating_pending.remove(key);
                app.rating_rev += 1;
                app.liked.retain(|entry| rating_key(entry) != key);
                app.content
                    .library
                    .set_track_liked(&undo_id, !previous.is_empty());
                app.liked.extend(previous);
                if was_disliked {
                    app.disliked.insert(key.to_owned());
                } else {
                    app.disliked.remove(key);
                }
                if app.page == page {
                    if let Some((index, track)) = removed {
                        if !app.content.tracks.iter().any(|t| rating_key(&t.id) == key) {
                            app.content
                                .tracks
                                .insert(index.min(app.content.tracks.len()), track);
                        }
                    }
                }
            },
            async move {
                if ensure && was_disliked {
                    return Ok((id, false));
                }
                api.set_like(uid, &id, dislike, remove).await?;
                if !remove {
                    if let Some((station, session, batch)) = wave {
                        let _ = api
                            .feedback(
                                &station,
                                Some(&session),
                                "dislike",
                                Some(&id),
                                batch.as_deref(),
                                None,
                                None,
                            )
                            .await;
                    }
                }
                Ok((id, remove))
            },
            move |a, r| {
                if a.auth_rev == rev {
                    a.view.rating_pending.remove(&pending_id);
                    match r {
                        Ok((id, remove)) => {
                            a.rating_rev += 1;
                            apply_rating(&mut a.liked, &mut a.disliked, &id, dislike, remove);
                            if a.page == Page::Library {
                                a.content.library.set_track_liked(&id, !remove && !dislike);
                            }
                            if (a.page == Page::Liked && (remove || dislike))
                                || (a.page == Page::Disliked && dislike && remove)
                            {
                                a.content
                                    .tracks
                                    .retain(|t| rating_key(&t.id) != rating_key(&id));
                            } else if a.page == Page::Disliked && dislike && !remove {
                                let title = a.content.title.clone();
                                a.load(Page::Disliked, &title);
                            }
                            if advance && a.player.serial == serial {
                                a.next(false);
                            }
                        }
                        Err(e) => {
                            a.error = e;
                            if ensure && advance && a.player.serial == serial {
                                a.next(false);
                            }
                        }
                    }
                }
            },
        );
    }
    pub(crate) fn request_ai_mark(&mut self, track: &TrackDto) {
        if slopless::cached(track).is_some() || self.player.ai_attempted.contains(&track.id)
            || self.player.ai_pending.len() >= 4 || self.player.ai_pending.contains(&track.id) { return; }
        let track = track.clone();
        let id = track.id.clone();
        self.player.ai_pending.insert(id.clone());
        let api = self.api.clone();
        let auth = self.auth_rev;
        self.task(async move { slopless::check(&api, &track).await }, move |a, _| {
            if a.auth_rev != auth { return; }
            a.player.ai_pending.remove(&id);
            if a.player.ai_attempted.len() >= 4096 { a.player.ai_attempted.clear(); }
            a.player.ai_attempted.insert(id);
        });
    }

    pub(crate) fn tick_ai(&mut self) {
        let Some(track) = self.current().cloned() else { return; };
        self.request_ai_mark(&track);
        if self.prefs.ai_action == preferences::AiAction::None || self.together.guest() || !self.playing()
            || !slopless::is_ai(&track) || !self.player.ai_handled.insert(track.id.clone()) { return; }
        match self.prefs.ai_action {
            preferences::AiAction::None => {}
            preferences::AiAction::Skip => self.next(false),
            preferences::AiAction::Dislike => self.rate_track(track.id, true, true, true),
        }
    }
}

pub(crate) fn rating_key(id: &str) -> &str {
    id.split(':').next().unwrap_or(id)
}

fn apply_rating(liked: &mut HashSet<String>, disliked: &mut HashSet<String>, id: &str, dislike: bool, remove: bool) {
    let key = rating_key(id);
    if dislike {
        liked.retain(|entry| rating_key(entry) != key);
        if remove {
            disliked.remove(key);
        } else {
            disliked.insert(key.to_owned());
        }
    } else {
        disliked.remove(key);
        liked.retain(|entry| rating_key(entry) != key);
        if !remove {
            liked.insert(id.to_owned());
        }
    }
}
