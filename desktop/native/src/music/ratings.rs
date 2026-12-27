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
        if !self.view.rating_pending.insert(id.clone()) {
            return;
        }
        let pending_id = id.clone();
        let uid = self.uid;
        let api = self.api.clone();
        let remove_like = self.liked.contains(&id);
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
        self.task(
            async move {
                let remove = if dislike {
                    let ids = api.disliked_ids(uid).await?;
                    let already = ids.iter().any(|entry| rating_key(entry) == rating_key(&id));
                    if ensure && already { return Ok((id, false)); }
                    already
                } else {
                    remove_like
                };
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
                                a.content.tracks.retain(|t| rating_key(&t.id) != rating_key(&id));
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
                            if ensure && advance && a.player.serial == serial { a.next(false); }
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
