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
        self.play_at(snapshot.index, snapshot.progress.max(0), !self.prefs.resume_autoplay);
    }

    pub(crate) fn trim_trailing_silence(&mut self) {
        if self.preview_active() { return; }
        if !self.prefs.trim_silence || !self.prefs.autoplay || !self.playing() || self.track_loading() || self.together.guest() { return; }
        if self.player.index + 1 >= self.player.queue.len() { return; }
        let Some(total) = self.current().and_then(|t| t.duration_ms) else { return; };
        if should_trim_tail(total, self.pos(), self.meter.quiet_ms.load(std::sync::atomic::Ordering::Relaxed)) {
            self.meter.quiet_ms.store(0, std::sync::atomic::Ordering::Relaxed);
            self.player.sink = None;
            self.next(true);
        }
    }

}

fn should_trim_tail(duration: i64, pos: i64, quiet_ms: u32) -> bool {
    duration > 20_000 && (1500..=5000).contains(&(duration - pos)) && quiet_ms >= 1000
}
