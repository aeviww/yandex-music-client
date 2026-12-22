use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct LrcLine {
    pub time_ms: i64,
    pub text: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct LrcLyrics {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration: Option<f64>,
    pub instrumental: bool,
    pub synced: bool,
    pub lines: Vec<LrcLine>,
    pub source: String,
}
