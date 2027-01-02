use super::*;

impl App {
    pub(crate) fn capture_playback_session(&mut self) -> bool {
        if self.preview_active() { return false; }
        if !self.prefs.resume_session {
            return self.prefs.sessions.remove(&self.uid).is_some();
        }
        if self.login || self.together.guest() || self.player.queue.is_empty() || self.player.index >= self.player.queue.len() {
            return false;
        }
        if self.player.queue.iter().any(|t| crate::together::is_room_file(&t.id) || t.id.starts_with("neuro:")) {
            return false;
        }
        let start = self.player.index.saturating_sub(20);
        let end = (start + 150).min(self.player.queue.len());
        let queue = self.player.queue[start..end].to_vec();
        let batches = if self.player.wave.is_some() {
            queue.iter().filter_map(|t| self.player.wave_batches.get(&t.id).map(|batch| (t.id.clone(), batch.clone()))).collect()
        } else {
            HashMap::new()
        };
        let progress = self.pos().max(0).min(self.current().and_then(|t| t.duration_ms).unwrap_or(i64::MAX).max(0));
        let snapshot = preferences::PlaybackSession {
            queue,
            index: self.player.index - start,
            progress,
            shuffle: self.player.shuffle,
            repeat: self.player.repeat,
            station: self.player.station.clone(),
            wave: self.player.wave.clone(),
            batches,
            wave_seeds: self.player.wave.as_ref().map(|_| self.player.wave_seeds.clone()).unwrap_or_default(),
            wave_seen: self.player.wave.as_ref().map(|_| self.player.wave_seen.clone()).unwrap_or_default(),
            wave_played: self.player.wave.as_ref().map(|_| self.player.wave_played.clone()).unwrap_or_default(),
            wave_sessions: if self.player.wave.is_some() {
                self.player.wave_sessions.iter()
                    .filter(|(id, _)| self.player.queue[start..end].iter().any(|t| &t.id == *id))
                    .map(|(id, session)| (id.clone(), session.clone()))
                    .collect()
            } else {
                HashMap::new()
            },
        };
        if self.prefs.sessions.get(&self.uid) == Some(&snapshot) { return false; }
        self.prefs.sessions.insert(self.uid, snapshot);
        true
    }

    pub(crate) fn tick_playback_session(&mut self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        if now - self.player.session_saved_at < 10. { return; }
        self.player.session_saved_at = now;
        if self.capture_playback_session() {
            self.save_prefs();
        }
    }

    pub(crate) fn restore_playback_session(&mut self) {
        if !self.prefs.resume_session || !self.player.queue.is_empty() || self.player.loading { return; }
        let Some(snapshot) = self.prefs.sessions.get(&self.uid).cloned() else { return; };
        if snapshot.queue.is_empty() || snapshot.index >= snapshot.queue.len() { return; }
        if self.uid == 0 && snapshot.queue.iter().any(|t| !t.id.starts_with("local:")) { return; }
        self.player.queue = snapshot.queue;
        self.player.shuffle = snapshot.shuffle;
        self.player.repeat = snapshot.repeat.min(2);
        self.player.station = snapshot.station;
        self.player.wave = snapshot.wave;
        self.player.wave_batches = snapshot.batches;
        self.player.wave_sessions = snapshot.wave_sessions;
        self.player.wave_seeds = snapshot.wave_seeds;
        self.player.wave_seen = snapshot.wave_seen;
        self.player.wave_played = snapshot.wave_played;
        if self.player.wave.is_some() {
            let session = self.player.wave.as_ref().unwrap();
            for track in &self.player.queue {
                if self.player.wave_batches.contains_key(&track.id) {
                    self.player.wave_sessions.entry(track.id.clone()).or_insert_with(|| session.clone());
                }
            }
            self.player.wave_played.extend(self.player.queue[..snapshot.index].iter()
                .map(|track| rating_key(&track.id).to_owned()));
        }
        self.play_at(snapshot.index, snapshot.progress.max(0), !self.prefs.resume_autoplay);
    }

    pub(crate) fn trim_trailing_silence(&mut self) {
        if self.preview_active() { return; }
        if !self.prefs.trim_silence || !self.prefs.autoplay || !self.playing() || self.track_loading() || self.together.guest() { return; }
        if self.player.index + 1 >= self.player.queue.len() { return; }
        let Some(total) = self.current().and_then(|t| t.duration_ms) else { return; };
        if should_trim_tail(total, self.pos(), self.meter.quiet_ms.load(std::sync::atomic::Ordering::Relaxed)) {
            self.meter.quiet_ms.store(0, std::sync::atomic::Ordering::Relaxed);
            self.wave_end_feedback(true);
            self.player.sink = None;
            self.next(true);
        }
    }

}

fn should_trim_tail(duration: i64, pos: i64, quiet_ms: u32) -> bool {
    duration > 20_000 && (1500..=5000).contains(&(duration - pos)) && quiet_ms >= 1000
}
