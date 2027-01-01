use super::*;
use crate::network::CheckedRequest;

impl Yandex {
    pub async fn new_releases(&self) -> Result<Vec<AlbumBriefDto>, String> {
        let resp = self
            .http
            .get(format!("{BASE}/landing-blocks/new-releases"))
            .header("Authorization", self.auth())
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err("Невалидный токен Яндекс Музыки".to_string());
        }
        let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(format!("Ошибка API Яндекса: {status}"));
        }
        let top = val
            .get("result")
            .or_else(|| val.get("payload"))
            .unwrap_or(&val);
        let empty = Vec::new();
        let arr = top
            .get("newReleases")
            .and_then(|v| v.as_array())
            .or_else(|| top.as_array())
            .unwrap_or(&empty);
        Ok(arr
            .iter()
            .take(40)
            .map(|item| {
                let album = item.get("album").cloned().unwrap_or_default();
                let missing = serde_json::Value::Null;
                let id = val_to_id(album.get("id").unwrap_or(&missing));
                let title = album
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Альбом")
                    .to_string();
                let cover_uri = str_at(&album, &["cover", "uri"]);
                let artist = item
                    .get("artists")
                    .and_then(|a| a.as_array())
                    .and_then(|a| a.first())
                    .and_then(|a| a.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let year = item
                    .get("releaseDate")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.get(0..4))
                    .and_then(|y| y.parse::<i64>().ok());
                AlbumBriefDto {
                    id,
                    title,
                    artist,
                    cover_url: img(cover_uri.as_deref(), "300x300"),
                    year,
                }
            })
            .filter(|a| !a.id.is_empty())
            .collect())
    }

    pub async fn neuro_items(&self) -> Result<Vec<NeuroItemDto>, String> {
        let resp = self
            .http
            .get(format!("{BASE}/landing/block/neuromusic_mobile/neuromusic"))
            .header("Authorization", self.auth())
            .send_checked("Данные Яндекс Музыки")
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err("Невалидный токен Яндекс Музыки".to_string());
        }
        let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(format!("Ошибка API Яндекса: {status}"));
        }
        let top = val
            .get("result")
            .or_else(|| val.get("payload"))
            .unwrap_or(&val);
        let items = top.get("items").and_then(|v| v.as_array()).cloned();
        Ok(items
            .unwrap_or_default()
            .iter()
            .filter_map(|item| {
                let station = item.get("stationId").and_then(|v| v.as_str())?;
                if item
                    .get("type")
                    .and_then(|v| v.as_str())
                    .map(|t| !t.eq_ignore_ascii_case("generative_station_item"))
                    .unwrap_or(false)
                {
                    return None;
                }
                Some(NeuroItemDto {
                    id: station.to_string(),
                    title: item
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Нейростанция")
                        .to_string(),
                    cover_url: img(item.get("imageUrl").and_then(|v| v.as_str()), "300x300"),
                    color: str_at(&item.clone(), &["style", "backgroundColor"]),
                    text_color: str_at(&item.clone(), &["style", "titleColor"]),
                })
            })
            .collect())
    }

    pub async fn neuro_stream(&self, station: &str) -> Result<NeuroStreamDto, String> {
        let station = station.trim();
        let result = self
            .get_result(&format!("/rotor/station/{station}/stream"))
            .await?;
        let data = result.get("data").cloned().unwrap_or_default();
        let stream_url = str_at(&result, &["stream", "url"]).unwrap_or_default();
        if stream_url.is_empty() {
            return Err("Стрим недоступен".to_string());
        }
        Ok(NeuroStreamDto {
            title: data
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Нейромузыка")
                .to_string(),
            subtitle: data
                .get("explanations")
                .and_then(|v| v.as_str())
                .or_else(|| data.get("subtitle").and_then(|v| v.as_str()))
                .unwrap_or("")
                .to_string(),
            cover_url: img(str_at(&data, &["imageUrl"]).as_deref(), "400x400"),
            color: str_at(&data, &["backgroundColor"]),
            stream_url,
        })
    }

    pub async fn search(&self, text: &str) -> Result<SearchDto, String> {
        let encoded = urlencode(text);
        let result = self
            .get_result(&format!(
                "/search?text={encoded}&type=all&page=0&nocorrect=false"
            ))
            .await?;

        let mut tracks = Vec::new();
        if let Some(arr) = result
            .get("tracks")
            .and_then(|t| t.get("results"))
            .and_then(|r| r.as_array())
        {
            for item in arr {
                if let Ok(t) = serde_json::from_value::<YTrack>(item.clone()) {
                    tracks.push(map_track(&t));
                }
            }
        }

        let mut artists = Vec::new();
        if let Some(arr) = result
            .get("artists")
            .and_then(|t| t.get("results"))
            .and_then(|r| r.as_array())
        {
            for item in arr.iter().take(12) {
                if let Ok(a) = serde_json::from_value::<YArtist>(item.clone()) {
                    artists.push(map_artist(&a));
                }
            }
        }

        let mut albums = Vec::new();
        if let Some(arr) = result
            .get("albums")
            .and_then(|t| t.get("results"))
            .and_then(|r| r.as_array())
        {
            for item in arr.iter().take(12) {
                if let Ok(a) = serde_json::from_value::<YAlbum>(item.clone()) {
                    albums.push(map_album_brief(&a));
                }
            }
        }

        let mut playlists = Vec::new();
        if let Some(arr) = result.get("playlists").and_then(|v| v.get("results")).and_then(|v| v.as_array()) {
            playlists.extend(arr.iter().take(12).filter_map(search_playlist));
        }
        let best = result.get("best");
        let best_type = best.and_then(|v| v.get("type")).and_then(|v| v.as_str());
        let best_result = best.and_then(|v| v.get("result"));
        let best_category = match best_type {
            Some("track") => Some(SearchCategory::Tracks),
            Some("artist") => Some(SearchCategory::Artists),
            Some("album") => Some(SearchCategory::Albums),
            Some("playlist") => Some(SearchCategory::Playlists),
            _ => None,
        };
        if let Some(item) = best_result {
            match best_category {
                Some(SearchCategory::Tracks) => if let Ok(raw) = serde_json::from_value::<YTrack>(item.clone()) {
                    let t = map_track(&raw); if !t.id.is_empty() { if let Some(i) = tracks.iter().position(|x| x.id == t.id) { tracks[..=i].rotate_right(1); } else { tracks.insert(0, t); } }
                },
                Some(SearchCategory::Artists) => if let Ok(raw) = serde_json::from_value::<YArtist>(item.clone()) {
                    let a = map_artist(&raw); if !a.id.is_empty() { if let Some(i) = artists.iter().position(|x| x.id == a.id) { artists[..=i].rotate_right(1); } else { artists.insert(0, a); } }
                },
                Some(SearchCategory::Albums) => if let Ok(raw) = serde_json::from_value::<YAlbum>(item.clone()) {
                    let a = map_album_brief(&raw); if !a.id.is_empty() { if let Some(i) = albums.iter().position(|x| x.id == a.id) { albums[..=i].rotate_right(1); } else { albums.insert(0, a); } }
                },
                Some(SearchCategory::Playlists) => if let Some(p) = search_playlist(item) {
                    if let Some(i) = playlists.iter().position(|x| x.owner_uid == p.owner_uid && x.kind == p.kind) { playlists[..=i].rotate_right(1); } else { playlists.insert(0, p); }
                },
                None => {},
            }
        }
        let mut search = SearchDto { tracks, artists, albums, playlists, order: Vec::new() };
        rank_search(text, best_category, &mut search);
        Ok(search)
    }

    pub async fn search_suggest(&self, part: &str) -> Result<Vec<String>, String> {
        let part = part.trim();
        if part.is_empty() {
            return Ok(Vec::new());
        }
        let result = self
            .get_result(&format!("/search/suggest?part={}", urlencode(part)))
            .await?;

        let mut out: Vec<String> = Vec::new();
        if let Some(best) = result
            .get("best")
            .and_then(|b| b.get("text"))
            .and_then(|v| v.as_str())
        {
            out.push(best.to_string());
        }
        if let Some(arr) = result.get("suggestions").and_then(|v| v.as_array()) {
            for item in arr {
                let text = match item {
                    serde_json::Value::String(value) => Some(value.clone()),
                    other => other
                        .get("text")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                };
                if let Some(text) = text {
                    out.push(text);
                }
            }
        }

        let mut seen = std::collections::HashSet::new();
        out.retain(|item| !item.trim().is_empty() && seen.insert(item.to_lowercase()));
        out.truncate(10);
        Ok(out)
    }

    pub async fn similar_tracks(&self, track_id: &str) -> Result<Vec<TrackDto>, String> {
        let result = self
            .get_result(&format!("/tracks/{track_id}/similar"))
            .await?;
        let items = result
            .get("similarTracks")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        Ok(items
            .into_iter()
            .filter_map(|raw| serde_json::from_value::<YTrack>(raw).ok())
            .map(|track| map_track(&track))
            .collect())
    }
}


pub(in crate::yandex) fn search_playlist(value: &serde_json::Value) -> Option<PlaylistDto> {
    let p: YPlaylist = serde_json::from_value(value.clone()).ok()?;
    let owner_uid = p.owner.and_then(|o| o.uid).or_else(|| value.get("uid").and_then(|x| x.as_i64()))?;
    let title = p.title.filter(|name| !name.trim().is_empty())?;
    (owner_uid > 0 && p.kind > 0).then(|| PlaylistDto {
        kind: p.kind, title, owner_uid: Some(owner_uid), track_count: p.track_count.unwrap_or(0),
        cover_url: cover_url(&p.cover.and_then(|c| c.uri).or(p.og_image)),
    })
}

fn normalized(s: &str) -> String {
    s.to_lowercase().chars().map(|c| if c == 'ё' { 'е' } else if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn name_score(query: &str, name: &str) -> i32 {
    let name = normalized(name);
    if query.is_empty() || name.is_empty() { return 0; }
    if name == query { return 1000; }
    if name.starts_with(query) { return 650; }
    if name.contains(query) { return 550; }
    if query.split_whitespace().all(|q| name.split_whitespace().any(|word| word.starts_with(q))) { return 450; }
    0
}

fn title_score(query: &str, title: &str, artist: &str) -> i32 {
    let direct = name_score(query, title);
    let combined = name_score(query, &format!("{artist} {title}"))
        .max(name_score(query, &format!("{title} {artist}")));
    let only_artist = name_score(query, artist) >= 650 && direct < 650;
    direct.max(if only_artist { 300 } else { combined.min(950) })
}

fn rank_search(query: &str, best: Option<SearchCategory>, results: &mut SearchDto) {
    use SearchCategory::*;
    let query = normalized(query);
    let track_score = |t: &TrackDto| title_score(&query, &t.title, &t.artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(" "));
    let album_score = |a: &AlbumBriefDto| title_score(&query, &a.title, &a.artist);
    let artist_score = |a: &ArtistDto| name_score(&query, &a.name);
    let playlist_score = |p: &PlaylistDto| name_score(&query, &p.title);
    results.tracks.sort_by_cached_key(|t| std::cmp::Reverse(track_score(t)));
    results.artists.sort_by_cached_key(|a| std::cmp::Reverse(artist_score(a)));
    results.albums.sort_by_cached_key(|a| std::cmp::Reverse(album_score(a)));
    results.playlists.sort_by_cached_key(|p| std::cmp::Reverse(playlist_score(p)));
    let mut scores = vec![
        (Tracks, results.tracks.first().map(track_score)),
        (Artists, results.artists.first().map(artist_score)),
        (Albums, results.albums.first().map(album_score)),
        (Playlists, results.playlists.first().map(playlist_score)),
    ];
    scores.retain(|(_, score)| score.is_some());
    scores.sort_by_key(|(category, score)| {
        let score = score.unwrap_or_default();
        // Exact title/name always wins over partial; API best resolves ties and weak matches.
        std::cmp::Reverse(score + if best == Some(*category) { if score >= 950 { 25 } else { 100 } } else { 0 })
    });
    results.order = scores.into_iter().map(|(category, _)| category).collect();
}

impl Yandex {
    pub(crate) async fn search_tracks_page(&self, query: &str, page: usize) -> Result<(Vec<TrackDto>,bool),String> {
        let text=urlencode(query);
        let result=self.get_result(&format!("/search?type=track&text={text}&page={page}&nocorrect=false")).await?;
        let section=&result["tracks"];
        let rows=section["results"].as_array().ok_or("Яндекс не вернул треки")?;
        let tracks=rows.iter().filter_map(|row|serde_json::from_value::<YTrack>(row.clone()).ok()).map(|raw|map_track(&raw)).filter(|track|!track.id.is_empty()).collect();
        let per_page=section["perPage"].as_u64().unwrap_or(rows.len() as u64);
        let more=!rows.is_empty() && section["total"].as_u64().is_some_and(|n| n>per_page*(page as u64+1));
        Ok((tracks,more))
    }
}
