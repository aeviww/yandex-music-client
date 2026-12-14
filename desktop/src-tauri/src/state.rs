use std::sync::Mutex;

#[derive(Clone)]
pub struct Session {
    pub token: String,
    pub uid: i64,
}

#[derive(Default)]
pub struct AppState {
    inner: Mutex<Option<Session>>,
    pub credentials: Mutex<Option<String>>,
}

impl AppState {
    pub fn session(&self) -> Result<Session, String> {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .ok_or_else(|| "Не авторизован".to_string())
    }

    pub fn set_session(&self, session: Session) {
        *self.inner.lock().unwrap_or_else(|e| e.into_inner()) = Some(session);
    }

    pub fn clear(&self) {
        *self.inner.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}
