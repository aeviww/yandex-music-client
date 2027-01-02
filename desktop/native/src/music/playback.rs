use super::*;

impl App {
    pub fn current(&self) -> Option<&TrackDto> {
        self.player.queue.get(self.player.index)
    }
    pub fn pos(&self) -> i64 {
        let missed = self
            .player
            .stream_status
            .as_ref()
            .map_or(0, |state| state.silent_ms());
        let played = self
            .player
            .sink
            .as_ref()
            .map_or(0, |sink| sink.get_pos().as_millis() as i64);
        self.player.position_bias + (played - missed).max(0)
    }
    pub fn seek_to(&mut self, ms: i64) {
        if let Some(sink) = &self.player.sink {
            if self.current().is_some_and(|t| t.id.starts_with("neuro:")) {
                return;
            }
            let paused = sink.is_paused();
            if self.player.stream_status.is_none()
                && sink
                    .try_seek(Duration::from_millis(ms.max(0) as u64))
                    .is_ok()
            {
                self.player.position_bias = 0;
                self.player.wave_start_pos = None;
            } else {
                self.play_at(self.player.index, ms.max(0), paused);
            }
            self.ctx.request_repaint();
        }
    }
    pub fn playing(&self) -> bool {
        self.player
            .sink
            .as_ref()
            .is_some_and(|s| !s.is_paused() && !s.empty())
    }
    pub fn volume(&self) {
        if let Some(s) = &self.player.sink {
            s.set_volume(if self.player.muted {
                0.
            } else {
                self.prefs.volume
            });
        }
    }
    pub fn toggle(&mut self) {
        if let Some(s) = &self.player.sink {
            if !s.empty() {
                if s.is_paused() {
                    s.play();
                    self.wave_start_feedback();
                } else {
                    s.pause()
                }
                return;
            }
        }
        if self.player.loading {
            return;
        }
        if self.current().is_some() {
            self.play(self.player.index)
        } else {
            self.start(0)
        }
    }
    pub fn play(&mut self, i: usize) {
        self.play_at(i, 0, false)
    }
    pub fn refresh_censor_catalog(&self) {
        let api = self.api.clone();
        self.task(async move { media::censor_refresh(&api).await }, |_, r| {
            if let Err(e) = r {
                eprintln!("[FckCensor] {e}");
            }
        });
    }
    pub fn retry_censor_catalog(&self) {
        let api = self.api.clone();
        let serial = self.player.serial;
        self.task(
            async move { media::refresh_catalog(&api, true).await },
            move |app, result| {
                if result.is_ok() && app.prefs.censor && app.player.serial == serial {
                    app.reload_current_source();
                }
            },
        );
    }
    pub fn reload_current_source(&mut self) {
        if self
            .current()
            .is_some_and(|t| !t.id.starts_with("local:") && !t.id.starts_with("neuro:"))
            && (self.player.sink.is_some() || self.player.loading)
        {
            let paused = self.player.sink.as_ref().is_some_and(|s| s.is_paused());
            self.play_at(self.player.index, self.pos(), paused);
        }
    }
    pub fn set_censor_original(&mut self, id: &str, original: bool) {
        let id = id.split(':').next().unwrap_or(id).to_owned();
        if original {
            self.prefs.censor_original.insert(id.clone());
        } else {
            self.prefs.censor_original.remove(&id);
        }
        self.save_prefs();
        if self
            .current()
            .is_some_and(|t| t.id.split(':').next() == Some(id.as_str()))
        {
            self.reload_current_source();
        }
    }
    pub fn change_quality(&mut self, key: &str) {
        if key == self.prefs.quality {
            return;
        }
        self.prefs.quality = key.into();
        self.save_prefs();
        if self.current().is_some_and(|t| !t.id.contains(':'))
            && (self.player.sink.is_some() || self.player.loading)
        {
            self.play_at(
                self.player.index,
                self.pos(),
                self.player.sink.as_ref().is_some_and(|s| s.is_paused()),
            );
        }
    }
    pub(crate) fn play_at(&mut self, mut i: usize, mut resume: i64, paused: bool) {
        if self.prefs.auto_skip_disliked && !self.together.guest() && !self.preview_active() {
            let next = if self.player.wave.is_some() && self.player.queue.get(i).is_some_and(|t| self.is_disliked(&t.id)) {
                let Some(next) = self.wave_next_index(i + 1) else {
                    self.request_wave_batch(true);
                    return;
                };
                next
            } else {
                next_allowed_track(&self.player.queue, &self.disliked, i)
            };
            if next != i {
                i = next;
                resume = 0;
            }
        }
        let Some(track) = self.player.queue.get(i) else {
            return;
        };
        let id = track.id.clone();
        let same_wave_track = resume > 0 && self.player.wave_started == Some(self.player.serial)
            && self.player.wave_ended != Some(self.player.serial)
            && self.current().is_some_and(|track| track.id == id);
        self.wave_mark_attempt(&id);
        let request = self.track_request(&id);
        let cached = self
            .player
            .prepared
            .as_ref()
            .filter(|(key, _)| key == &request)
            .and_then(|(_, prepared)| prepared.reusable());
        let prefetch = self
            .player
            .prefetch
            .take()
            .filter(|next| next.request == request);
        let active_request = request.clone();
        let offset = Duration::from_millis(resume.max(0) as u64);
        let room_mp3 = self
            .together
            .mp3
            .audio(&id)
            .or_else(|| self.fallback_audio(&id));
        let requested_id = id.clone();
        let using_room_mp3 = room_mp3.is_some();
        let guest = self.together.guest();

        self.meter.quiet_ms.store(0, std::sync::atomic::Ordering::Relaxed);
        self.player.position_bias = resume.max(0);
        self.player.stream_status = None;
        self.player.shuffle_next = None;
        if self.player.wave_job_session.is_none() || self.player.wave_job_session != self.player.wave {
            self.player.wave_job_session = None;
            self.player.fetching = false;
        }
        self.player.wave_advance = false;
        self.player.stream_label.clear();
        for b in &self.meter.spectrum {
            b.store(0, std::sync::atomic::Ordering::Relaxed);
        }
        self.player.index = i;
        self.player.sink = None;
        self.player.serial += 1;
        if same_wave_track {
            self.player.wave_started = Some(self.player.serial);
            self.player.wave_start_pos = None;
        }
        self.player.loading = true;
        let serial = self.player.serial;
        let api = self.api.clone();
        let uid = self.uid;
        self.error.clear();
        if self.page == Page::Lyrics && (resume == 0 || self.content.lyrics.is_empty()) {
            self.load(Page::Lyrics, "Текст песни")
        }
        self.task(
            async move {
                if let Some(bytes) = room_mp3 {
                    return media::guarded(std::io::Cursor::new(bytes))
                        .map(|source| media::Started::local(source, "MP3 комнаты", offset));
                }
                if crate::together::is_room_file(&id) {
                    return Err("MP3 комнаты ещё недоступен".into());
                }
                if guest && uid == 0 {
                    return Err("Войди в Яндекс Музыку, чтобы слушать треки каталога".into());
                }
                if let Some(path) = id.strip_prefix("local:") {
                    return media::local_file(path, offset).await;
                }
                media::source(&api, request, cached, prefetch, offset).await
            },
            move |a, r| {
                if serial != a.player.serial {
                    return;
                }
                a.player.loading = false;
                if r.is_err() && !using_room_mp3 && a.request_room_fallback(&requested_id) {
                    return;
                }
                let result = r.and_then(|started| {
                    let media::Started {
                        sound: source,
                        label,
                        state,
                        cached,
                        seeked,
                    } = started;
                    if !seeked {
                        a.player.position_bias = 0;
                        a.error = "Этот формат не поддерживает перемотку".into();
                    }
                    a.player.stream_label = label;
                    if a.player.stream.is_none() {
                        let (stream, handle) =
                            OutputStream::try_default().map_err(|e| e.to_string())?;
                        a.player.stream = Some(stream);
                        a.player.sink = Some(Sink::try_new(&handle).map_err(|e| e.to_string())?);
                        a.player.output = Some(handle);
                    } else {
                        a.player.sink = Some(
                            Sink::try_new(a.player.output.as_ref().ok_or("Нет аудиоустройства")?)
                                .map_err(|e| e.to_string())?,
                        );
                    }
                    a.player.stream_status = state;
                    a.player.prepared = cached.map(|prepared| (active_request, prepared));
                    if let Some(d) = source.total_duration() {
                        if let Some(track) = a.player.queue.get_mut(a.player.index) {
                            track.duration_ms = Some(d.as_millis() as _);
                        }
                    }
                    if paused {
                        if let Some(s) = &a.player.sink {
                            s.pause();
                        }
                    }
                    a.volume();
                    a.apply_eq();
                    let source = audio::Audio::new(source, a.meter.clone());
                    let source = if resume > 0 { source.fade_in() } else { source };
                    a.player.sink.as_ref().unwrap().append(source);
                    if !a.preview_active() { a.begin_stats(); }
                    if !paused { a.wave_start_feedback(); }
                    Ok(())
                });
                if let Err(e) = result {
                    a.player.position_bias = 0;
                    a.error = e;
                }
            },
        );
    }

    pub(super) fn track_request(&self, id: &str) -> media::TrackRequest {
        media::TrackRequest {
            id: id.into(),
            quality: if self.preview_active() { "smart_preview".into() } else { self.prefs.quality.clone() },
            censor: !self.preview_active() && self.prefs.censor
                && !self
                    .prefs
                    .censor_original
                    .contains(id.split(':').next().unwrap_or(id)),
        }
    }

    pub(crate) fn track_loading(&self) -> bool {
        self.player.loading
            || (self.playing()
                && self
                    .player
                    .stream_status
                    .as_ref()
                    .is_some_and(|status| status.buffering()))
    }

}

fn next_allowed_track(queue: &[TrackDto], disliked: &HashSet<String>, mut index: usize) -> usize {
    for _ in 0..30 {
        if index + 1 >= queue.len() || !queue.get(index).is_some_and(|t| disliked.contains(rating_key(&t.id))) { break; }
        index += 1;
    }
    index
}
