//! Downloads a FckCensorData recording and names it after the track it replaces.
use super::*;
use lofty::{
    config::WriteOptions,
    file::{FileType, TaggedFileExt},
    probe::Probe,
    tag::{Accessor, Tag, TagExt},
};
use std::io::Cursor;

const MAX: usize = 250 * 1024 * 1024;

pub struct Downloaded {
    path: PathBuf,
    _dir: tempfile::TempDir,
}
impl Downloaded {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Yandex shows the tags, and falls back to the file name when there are none.
fn file_name(artist: &str, title: &str, ext: &str) -> String {
    let clean: String = format!("{artist} - {title}")
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .take(120)
        .collect();
    format!("{}.{ext}", clean.trim().trim_end_matches('.'))
}

fn extension(kind: FileType) -> Option<&'static str> {
    Some(match kind {
        FileType::Mpeg => "mp3",
        FileType::Flac => "flac",
        FileType::Mp4 => "m4a",
        FileType::Aac => "aac",
        FileType::Opus | FileType::Vorbis => "ogg",
        FileType::Wav => "wav",
        _ => return None,
    })
}

fn write(bytes: Vec<u8>, artist: &str, title: &str) -> Result<Downloaded, String> {
    let unreadable = || "Файл FckCensor повреждён".to_string();
    let probe = Probe::new(Cursor::new(bytes.as_slice()))
        .guess_file_type()
        .map_err(|_| unreadable())?;
    let ext = probe.file_type().and_then(extension).ok_or_else(unreadable)?;
    let tagged = probe.read().map_err(|_| unreadable())?;
    let mut tag = tagged
        .primary_tag()
        .cloned()
        .unwrap_or_else(|| Tag::new(tagged.primary_tag_type()));
    tag.set_title(title.into());
    tag.set_artist(artist.into());
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let path = dir.path().join(file_name(artist, title, ext));
    std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    if tag.save_to_path(&path, WriteOptions::default()).is_err() {
        // A file without fresh tags is still the right recording.
        std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    }
    Ok(Downloaded { path, _dir: dir })
}

pub async fn track(api: &Yandex, row: &Row) -> Result<Downloaded, String> {
    let url = media::replacement_url(&row.old.id).ok_or("Этого трека нет в FckCensor")?;
    let mut response = api
        .http
        .get(url)
        .timeout(Duration::from_secs(180))
        .send_checked("Аудио FckCensor")
        .await?;
    if !response.status().is_success() {
        return Err(format!("FckCensor ответил {}", response.status().as_u16()));
    }
    let mut bytes = Vec::with_capacity(response.content_length().unwrap_or(0).min(MAX as u64) as usize);
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Скачивание из FckCensor прервалось")?
    {
        if bytes.len() + chunk.len() > MAX {
            return Err("Файл FckCensor слишком большой".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    let (artist, title) = (row.artist.clone(), row.name.clone());
    tokio::task::spawn_blocking(move || write(bytes, &artist, &title))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One silent MPEG-1 Layer III frame is 417 bytes at 128 kbit/s.
    fn silence() -> Vec<u8> {
        let mut frame = vec![0xff, 0xfb, 0x90, 0x00];
        frame.resize(417, 0);
        frame.repeat(20)
    }

    #[test]
    fn names_and_tags_come_from_the_replaced_track() {
        let file = write(silence(), "AC/DC", "Что? Где").unwrap();
        assert_eq!(file.path().file_name().unwrap(), "AC DC - Что  Где.mp3");
        let tagged = Probe::open(file.path()).unwrap().read().unwrap();
        let tag = tagged.primary_tag().unwrap();
        assert_eq!(tag.title().as_deref(), Some("Что? Где"));
        assert_eq!(tag.artist().as_deref(), Some("AC/DC"));
        assert!(write(b"<html>404</html>".to_vec(), "a", "b").is_err());
    }

    #[tokio::test]
    #[ignore = "ходит в сеть"]
    async fn downloads_a_real_recording() {
        let api = Yandex::new("");
        media::refresh_catalog(&api, true).await.unwrap();
        let row = Row::sample("88057589");
        let file = track(&api, &row).await.unwrap();
        assert!(std::fs::metadata(file.path()).unwrap().len() > 500_000);
        assert_eq!(file.path().extension().unwrap(), "mp3");
    }
}
