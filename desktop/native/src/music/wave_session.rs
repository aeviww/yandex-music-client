use super::*;
use tokio::sync::{mpsc, oneshot};

const MAX_REQUESTS: usize = 4;
const MAX_REMOTE_QUEUE: usize = 96;
const EMPTY_WAVE: &str = "Волна не нашла новых треков";

pub(crate) enum WaveRequest {
    New,
    Continue(String),
}

pub(crate) fn wave_seed_plan(station: &str, settings: Option<&StationInfoDto>) -> Vec<String> {
    let mut seeds = yandex::wave_seeds(station);
    if let Some(settings) = settings {
        for (prefix, value, default, options) in [
            ("settingMoodEnergy", settings.mood_energy.as_deref(), "all", &settings.moods),
            ("settingDiversity", settings.diversity.as_deref(), "default", &settings.diversities),
            ("settingLanguage", settings.language.as_deref(), "any", &settings.languages),
        ] {
            let category = format!("{prefix}:");
            let has_explicit_seed = seeds.iter().any(|seed| seed.starts_with(&category)
                || options.iter().any(|option| option.serialized_seed.as_ref() == Some(seed)));
            if has_explicit_seed {
                continue;
            }
            if let Some(value) = value.filter(|value| !value.is_empty()) {
                let setting = options.iter().find(|option| option.value == value);
                if setting.and_then(|option| option.unspecified).unwrap_or(value == default) {
                    continue;
                }
                let seed = setting.and_then(|option| option.serialized_seed.clone())
                    .filter(|seed| !seed.is_empty()).unwrap_or_else(|| format!("{prefix}:{value}"));
                seeds.push(seed);
            }
        }
    }
    seeds
}

fn wave_track_key(id: &str) -> Option<&str> {
    let key = rating_key(id);
    // Playback queues also contain local paths, neuro streams and room files.
    let catalog = !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_digit());
    let uploaded = key.len() == 36 && key.bytes().enumerate().all(|(index, byte)| {
        if matches!(index, 8 | 13 | 18 | 23) { byte == b'-' } else { byte.is_ascii_hexdigit() }
    });
    (catalog || uploaded).then_some(key)
}

fn remote_wave_queue(seen: &[String]) -> Vec<String> {
    let mut unique = HashSet::new();
    let mut queue: Vec<_> = seen.iter().rev()
        .filter_map(|id| wave_track_key(id))
        .filter(|id| unique.insert(*id))
        .take(MAX_REMOTE_QUEUE)
        .map(str::to_owned)
        .collect();
    queue.reverse();
    queue
}

pub(crate) async fn fetch_wave(
    api: &Yandex,
    station: &str,
    seeds: &[String],
    mut mode: WaveRequest,
    seen: &[String],
    excluded: &HashSet<String>,
) -> Result<WaveResponse, String> {
    let mut known: HashSet<_> = seen.iter().filter_map(|id| wave_track_key(id)).map(str::to_owned).collect();
    let mut recent = remote_wave_queue(seen);
    let mut recovered = false;
    for _ in 0..MAX_REQUESTS {
        let result = match &mode {
            WaveRequest::New => api.wave_session(station, None, &recent, Some(seeds), None).await,
            WaveRequest::Continue(session) => api.wave_session(station, Some(session), &recent, None, None).await,
        };
        let mut batch = match result {
            Ok(batch) if batch.stale && !recovered && !matches!(mode, WaveRequest::New) => {
                recovered = true;
                mode = WaveRequest::New;
                continue;
            }
            Err(error) if !recovered && !matches!(mode, WaveRequest::New) &&
                (error.starts_with("Ошибка API Яндекса: 404 ") || error.starts_with("Ошибка API Яндекса: 410 ")) => {
                recovered = true;
                mode = WaveRequest::New;
                continue;
            }
            Ok(batch) if !batch.stale => batch,
            Ok(_) => return Err(EMPTY_WAVE.into()),
            Err(error) => return Err(error),
        };
        let session = batch.radio_session_id.as_ref().ok_or("Яндекс Музыка не вернула сессию волны")?;
        let batch_ids: HashSet<_> = batch.tracks.iter()
            .filter_map(|track| wave_track_key(&track.id)).collect();
        recent.retain(|id| !batch_ids.contains(id.as_str()));
        recent.extend(batch.tracks.iter().filter_map(|track| wave_track_key(&track.id)).map(str::to_owned));
        recent = remote_wave_queue(&recent);
        batch.tracks.retain(|track| {
            wave_track_key(&track.id).is_some_and(|id| {
                known.insert(id.to_owned()) && !excluded.contains(id)
            })
        });
        if !batch.tracks.is_empty() {
            return Ok(batch);
        }
        // Even a duplicate-only batch advances the recommendation endpoint.
        // Echo its IDs in the next queue, without reporting artificial skips.
        if !matches!(&mode, WaveRequest::Continue(previous) if previous == session) {
            mode = WaveRequest::Continue(session.clone());
        }
    }
    Err(EMPTY_WAVE.into())
}

pub(crate) struct WaveFeedback {
    session: String,
    batch: Option<String>,
    kind: &'static str,
    track: Option<String>,
    played: Option<f64>,
    length: Option<f64>,
    timestamp: String,
}

pub(crate) enum WaveFeedbackJob {
    Event(WaveFeedback),
    Flush(oneshot::Sender<()>),
}

impl App {
    pub(super) fn request_wave_batch(&mut self, advance: bool) {
        let Some(session) = self.player.wave.clone() else { return; };
        if self.current().is_none() || self.together.guest() || self.preview_active() {
            return;
        }
        self.player.wave_advance |= advance;
        if self.player.fetching {
            return;
        }
        self.player.fetching = true;
        self.player.wave_job_session = Some(session.clone());
        let station = self.player.station.clone();
        let seeds = if self.player.wave_seeds.is_empty() {
            wave_seed_plan(&station, None)
        } else {
            self.player.wave_seeds.clone()
        };
        let seen = self.wave_known_ids();
        let excluded = self.wave_excluded();
        let api = self.api.clone();
        let mode = WaveRequest::Continue(session.clone());
        let auth = self.auth_rev;
        let feedback = self.flush_wave_feedback();
        self.task(
            async move {
                wait_wave_feedback(feedback).await;
                fetch_wave(&api, &station, &seeds, mode, &seen, &excluded).await
            },
            move |app, result| {
                if auth != app.auth_rev || app.player.wave.as_ref() != Some(&session)
                    || app.player.wave_job_session.as_ref() != Some(&session) {
                    return;
                }
                app.player.fetching = false;
                app.player.wave_job_session = None;
                let advance = std::mem::take(&mut app.player.wave_advance);
                match result {
                    Ok(mut wave) => {
                        // Manual queue edits can happen while the API is returning.
                        let known: HashSet<_> = app.wave_known_ids().into_iter()
                            .filter_map(|id| wave_track_key(&id).map(str::to_owned)).collect();
                        wave.tracks.retain(|track| wave_track_key(&track.id)
                            .is_some_and(|id| !known.contains(id)) &&
                            (!app.prefs.auto_skip_disliked || !app.is_disliked(&track.id)));
                        if wave.tracks.is_empty() {
                            if advance { app.advance_wave(); }
                            return;
                        }
                        app.append_wave(wave);
                        if advance {
                            app.advance_wave();
                        }
                    }
                    Err(error) if advance => {
                        if let Some(sink) = &app.player.sink {
                            sink.pause();
                        }
                        app.error = error;
                    }
                    Err(_) => {}
                }
            },
        );
    }

    pub(super) fn continue_with_wave(&mut self) {
        if self.player.fetching { return; }
        let Some(current) = self.current() else { return; };
        let station = match wave_track_key(&current.id) {
            Some(id) => format!("track:{id}"),
            None => "user:onyourwave".into(),
        };
        let seen = self.wave_known_ids();
        let seeds = wave_seed_plan(&station, None);
        let excluded = self.wave_excluded();
        let api = self.api.clone();
        let (serial, auth) = (self.player.serial, self.auth_rev);
        self.player.fetching = true;
        self.task(
            async move {
                let wave = fetch_wave(&api, &station, &seeds, WaveRequest::New, &seen, &excluded).await?;
                Ok((wave, seeds, seen))
            },
            move |app, result| {
                if app.auth_rev != auth || app.player.serial != serial { return; }
                app.player.fetching = false;
                match result {
                    Ok((wave, seeds, seen)) => {
                        app.player.station = wave.station_id.clone();
                        app.player.wave_seeds = seeds;
                        app.player.wave_seen = seen;
                        app.player.wave_played.clear();
                        app.player.wave_batches.clear();
                        app.player.wave_sessions.clear();
                        app.player.shuffle = false;
                        let first = app.player.queue.len();
                        app.append_wave(wave);
                        app.play(first);
                    }
                    Err(error) => {
                        if let Some(sink) = &app.player.sink { sink.pause(); }
                        app.error = error;
                    }
                }
            },
        );
    }

    pub(crate) fn wave_excluded(&self) -> HashSet<String> {
        if self.prefs.auto_skip_disliked { self.disliked.clone() } else { HashSet::new() }
    }

    pub(crate) fn wave_known_ids(&self) -> Vec<String> {
        let mut ids: Vec<_> = self.view.wave_recent.iter().cloned().collect();
        if self.player.wave.is_some() {
            ids.extend(self.player.wave_seen.iter().cloned());
        }
        ids.extend(self.player.queue.iter().map(|track| track.id.clone()));
        ids
    }

    pub(crate) fn apply_wave_settings(&mut self, wave: WaveResponse, seeds: Vec<String>) -> bool {
        let known: HashSet<_> = self.wave_known_ids().into_iter()
            .filter_map(|id| wave_track_key(&id).map(str::to_owned)).collect();
        let mut wave = wave;
        wave.tracks.retain(|track| wave_track_key(&track.id).is_some_and(|id| !known.contains(id))
            && (!self.prefs.auto_skip_disliked || !self.is_disliked(&track.id)));
        if wave.tracks.is_empty() || self.current().is_none() {
            return false;
        }
        let keep = self.player.index + 1;
        self.player.queue.truncate(keep);
        self.player.prefetch = None;
        self.player.shuffle_next = None;
        self.player.wave_seeds = seeds;
        self.player.fetching = false;
        self.player.wave_job_session = None;
        let advance = std::mem::take(&mut self.player.wave_advance);
        self.append_wave(wave);
        if advance {
            self.advance_wave();
        }
        true
    }

    pub(crate) fn append_wave(&mut self, wave: WaveResponse) {
        let session = wave.radio_session_id.expect("fetch_wave validates the session");
        self.player.wave = Some(session.clone());
        for track in &wave.tracks {
            self.player.wave_seen.push(track.id.clone());
            self.player.wave_sessions.insert(track.id.clone(), session.clone());
            if let Some(batch) = &wave.batch_id {
                self.player.wave_batches.insert(track.id.clone(), batch.clone());
            }
        }
        self.player.queue.extend(wave.tracks);
        self.sync_wave_view();
    }

    pub(super) fn sync_wave_view(&mut self) {
        if matches!(self.page, Page::Queue)
            || (self.page == Page::Wave && self.view.station == self.player.station)
        {
            self.content.tracks = self.player.queue.clone();
            self.content.session = self.player.wave.clone();
            self.content.wave_seeds = self.player.wave_seeds.clone();
            self.content.wave_batches = self.player.wave_batches.clone();
        }
    }

    fn advance_wave(&mut self) {
        if let Some(index) = self.next_index(false) {
            self.play(index);
        } else {
            if let Some(sink) = &self.player.sink { sink.pause(); }
            self.error = EMPTY_WAVE.into();
        }
    }

    pub(super) fn wave_origin(&self, id: &str) -> Option<(String, Option<String>)> {
        let active = self.player.wave.as_ref()?;
        let batch = self.player.wave_batches.get(id).cloned();
        let session = self.player.wave_sessions.get(id).or_else(|| batch.as_ref().map(|_| active))?;
        Some((session.clone(), batch))
    }

    pub(super) fn wave_mark_attempt(&mut self, id: &str) {
        if self.player.wave.is_some() {
            if let Some(id) = wave_track_key(id) {
                self.player.wave_played.insert(id.to_owned());
                let recent = &mut self.view.wave_recent;
                recent.retain(|entry| entry != id);
                recent.push_back(id.to_owned());
                if recent.len() > 500 {
                    recent.pop_front();
                }
            }
        }
    }

    pub(super) fn wave_start_feedback(&mut self) {
        if self.preview_active() || self.together.guest() || self.player.wave_started == Some(self.player.serial) {
            return;
        }
        let Some(track) = self.current().map(|t| t.id.clone()) else { return; };
        let Some((session, batch)) = self.wave_origin(&track) else { return; };
        self.player.wave_started = Some(self.player.serial);
        self.player.wave_start_pos = Some(self.pos());
        if self.player.wave_announced.insert(session.clone()) {
            self.queue_wave_feedback(session.clone(), batch.clone(), "radioStarted", None, None, None);
        }
        self.queue_wave_feedback(session, batch, "trackStarted", Some(track), None, None);
    }

    pub(crate) fn wave_end_feedback(&mut self, auto: bool) {
        if self.preview_active() || self.together.guest() || self.player.wave_ended == Some(self.player.serial)
            || self.player.wave_started != Some(self.player.serial) {
            return;
        }
        let Some(track) = self.current() else { return; };
        let id = track.id.clone();
        let length = track.duration_ms.map(|ms| ms.max(0) as f64 / 1000.);
        let Some((session, batch)) = self.wave_origin(&id) else { return; };
        let played = self.player.wave_start_pos.map(|start| {
            let elapsed = (self.pos() - start).max(0) as f64 / 1000.;
            elapsed.min(length.unwrap_or(elapsed))
        });
        self.player.wave_ended = Some(self.player.serial);
        if auto {
            self.queue_wave_feedback(session, batch, "trackFinished", Some(id), played, length);
        } else {
            self.queue_wave_feedback(session, batch, "skip", Some(id), played, None);
        }
    }

    pub(super) fn queue_wave_feedback(
        &mut self, session: String, batch: Option<String>, kind: &'static str,
        track: Option<String>, played: Option<f64>, length: Option<f64>,
    ) {
        let send = self.player.wave_feedback.get_or_insert_with(|| {
            let (send, mut receive) = mpsc::unbounded_channel();
            let api = self.api.clone();
            tokio::spawn(async move {
                while let Some(job) = receive.recv().await {
                    if receive.is_closed() { break; }
                    match job {
                        WaveFeedbackJob::Event(event) => {
                            let _ = api.wave_feedback(
                                &event.session, event.kind, event.track.as_deref(),
                                event.batch.as_deref(), event.played, event.length, Some(&event.timestamp),
                            ).await;
                        }
                        WaveFeedbackJob::Flush(done) => { let _ = done.send(()); }
                    }
                }
            });
            send
        });
        let _ = send.send(WaveFeedbackJob::Event(WaveFeedback {
            session, batch, kind, track, played, length,
            timestamp: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        }));
    }

    fn flush_wave_feedback(&self) -> Option<oneshot::Receiver<()>> {
        let send = self.player.wave_feedback.as_ref()?;
        let (done, wait) = oneshot::channel();
        send.send(WaveFeedbackJob::Flush(done)).ok()?;
        Some(wait)
    }
}

async fn wait_wave_feedback(wait: Option<oneshot::Receiver<()>>) {
    if let Some(wait) = wait {
        let _ = tokio::time::timeout(Duration::from_secs(2), wait).await;
    }
}
