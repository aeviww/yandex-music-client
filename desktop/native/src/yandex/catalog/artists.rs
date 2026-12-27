use super::*;
fn host_of(href: &str) -> String {
    let without_scheme = href.split_once("://").map(|(_, rest)| rest).unwrap_or(href);
    let host = without_scheme
        .split('/')
        .next()
        .unwrap_or(without_scheme)
        .trim_start_matches("www.");
    host.to_string()
}

fn network_from_href(href: &str) -> Option<String> {
    let host = host_of(href).to_lowercase();
    let known = [
        ("vk.com", "vk"),
        ("vkontakte.ru", "vk"),
        ("t.me", "telegram"),
        ("telegram.me", "telegram"),
        ("instagram.com", "instagram"),
        ("youtube.com", "youtube"),
        ("youtu.be", "youtube"),
        ("twitter.com", "twitter"),
        ("x.com", "twitter"),
        ("tiktok.com", "tiktok"),
        ("facebook.com", "facebook"),
        ("soundcloud.com", "soundcloud"),
        ("spotify.com", "spotify"),
        ("apple.com", "apple"),
        ("bandcamp.com", "bandcamp"),
        ("twitch.tv", "twitch"),
        ("dzen.ru", "dzen"),
        ("ok.ru", "ok"),
    ];
    known
        .iter()
        .find(|(domain, _)| host == *domain || host.ends_with(&format!(".{domain}")))
        .map(|(_, name)| (*name).to_string())
}

fn network_title(network: &str) -> String {
    match network {
        "vk" => "ВКонтакте",
        "telegram" => "Telegram",
        "instagram" => "Instagram",
        "youtube" => "YouTube",
        "twitter" => "X",
        "tiktok" => "TikTok",
        "facebook" => "Facebook",
        "soundcloud" => "SoundCloud",
        "spotify" => "Spotify",
        "apple" => "Apple Music",
        "bandcamp" => "Bandcamp",
        "twitch" => "Twitch",
        "dzen" => "Дзен",
        "ok" => "Одноклассники",
        other => other,
    }
    .to_string()
}

impl Yandex {
    pub async fn artist_cover(&self, id: &str) -> Result<Option<String>, String> {
        let id = urlencode(id);
        let data = self
            .get_result(&format!("/artists/{id}/brief-info"))
            .await?;
        let cover = str_at(&data, &["artist", "cover", "uri"])
            .or_else(|| str_at(&data, &["artist", "ogImage"]));
        Ok(img(cover.as_deref(), "100x100"))
    }

    pub async fn artist_tracks(&self, artist_id: &str) -> Result<Vec<TrackDto>, String> {
        self.artist_pages(artist_id, "tracks", "tracks", |item| {
            serde_json::from_value::<YTrack>(item)
                .ok()
                .map(|track| map_track(&track))
        })
        .await
    }

    pub async fn artist_albums(&self, artist_id: &str) -> Result<Vec<AlbumBriefDto>, String> {
        self.artist_pages(artist_id, "direct-albums", "albums", |item| {
            serde_json::from_value::<YAlbum>(item)
                .ok()
                .map(|album| map_album_brief(&album))
        })
        .await
    }

    async fn artist_pages<T>(
        &self,
        id: &str,
        endpoint: &str,
        field: &str,
        map: impl Fn(serde_json::Value) -> Option<T>,
    ) -> Result<Vec<T>, String> {
        let id = urlencode(id);
        const PAGE_SIZE: u64 = 100;
        let mut page = 0;
        let mut read = 0;
        let mut seen = std::collections::HashSet::new();
        let mut output = Vec::new();
        loop {
            let result = self
                .get_result(&format!(
                    "/artists/{id}/{endpoint}?page={page}&page-size={PAGE_SIZE}"
                ))
                .await?;
            let items = result
                .get(field)
                .and_then(|value| value.as_array())
                .or_else(|| result.as_array())
                .ok_or("Не удалось прочитать список артиста")?;
            if items.is_empty() {
                break;
            }
            let pager = result.get("pager");
            let total = pager
                .and_then(|pager| pager.get("total"))
                .and_then(|value| value.as_u64());
            let per_page = pager
                .and_then(|pager| pager.get("perPage"))
                .and_then(|value| value.as_u64())
                .filter(|size| *size > 0)
                .unwrap_or(PAGE_SIZE);
            let before = seen.len();
            for item in items {
                let key = item.get("id").map(val_to_id).unwrap_or_default();
                if !key.is_empty() && seen.insert(key) {
                    if let Some(item) = map(item.clone()) {
                        output.push(item);
                    }
                }
            }
            read += items.len() as u64;
            if seen.len() == before
                || total.map_or((items.len() as u64) < per_page, |total| read >= total)
            {
                break;
            }
            page += 1;
        }
        Ok(output)
    }

    pub async fn artist(&self, artist_id: &str) -> Result<ArtistPageDto, String> {
        let result = self
            .get_result(&format!("/artists/{artist_id}/brief-info"))
            .await?;

        let artist = result.get("artist").cloned().unwrap_or_default();
        let name = artist
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Артист")
            .to_string();
        let cover = str_at(&artist, &["cover", "uri"]);
        let description = str_at(&artist, &["description", "text"]);
        let counts = |key: &str| {
            artist
                .get("counts")
                .and_then(|c| c.get(key))
                .and_then(|v| v.as_i64())
        };
        let listeners = result
            .get("stats")
            .and_then(|s| s.get("lastMonthListeners"))
            .and_then(|v| v.as_i64())
            .or_else(|| {
                artist
                    .get("ratings")
                    .and_then(|r| r.get("month"))
                    .and_then(|v| v.as_i64())
            });
        let likes = artist
            .get("likesCount")
            .and_then(|v| v.as_i64())
            .or_else(|| {
                result
                    .get("stats")
                    .and_then(|s| s.get("likesCount"))
                    .and_then(|v| v.as_i64())
            });
        let tracks_count = counts("tracks");
        let albums_count = counts("directAlbums");
        let links = artist
            .get("links")
            .and_then(|l| l.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|raw| {
                        let href = raw.get("href").and_then(|v| v.as_str())?;
                        let network = raw
                            .get("socialNetwork")
                            .and_then(|v| v.as_str())
                            .map(|s| s.trim().to_lowercase())
                            .filter(|s| !s.is_empty())
                            .or_else(|| network_from_href(href));
                        let kind = raw
                            .get("type")
                            .and_then(|v| v.as_str())
                            .map(|s| s.trim().to_lowercase())
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| {
                                if network.is_some() {
                                    "social".to_string()
                                } else {
                                    "official".to_string()
                                }
                            });
                        let raw_title = raw
                            .get("title")
                            .and_then(|v| v.as_str())
                            .map(|s| s.trim())
                            .filter(|s| !s.is_empty());
                        let title = raw_title
                            .map(|s| s.to_string())
                            .or_else(|| network.as_deref().map(network_title))
                            .unwrap_or_else(|| host_of(href));
                        Some(ArtistLinkDto {
                            title,
                            href: href.to_string(),
                            kind,
                            network,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let genres = artist
            .get("genres")
            .and_then(|g| g.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let mut covers: Vec<String> = result
            .get("allCovers")
            .and_then(|c| c.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|c| c.get("uri").and_then(|u| u.as_str()))
                    .filter_map(|u| img(Some(u), "1000x1000"))
                    .collect()
            })
            .unwrap_or_default();
        if let Some(main) = img(cover.as_deref(), "1000x1000") {
            if !covers.iter().any(|c| c == &main) {
                covers.insert(0, main);
            }
        }

        let mut tracks = Vec::new();
        if let Some(arr) = result.get("popularTracks").and_then(|t| t.as_array()) {
            for raw in arr.iter().take(30) {
                if let Ok(t) = serde_json::from_value::<YTrack>(raw.clone()) {
                    tracks.push(map_track(&t));
                }
            }
        }

        let mut albums = Vec::new();
        for key in ["albums", "alsoAlbums"] {
            if let Some(arr) = result.get(key).and_then(|a| a.as_array()) {
                for raw in arr {
                    if let Ok(a) = serde_json::from_value::<YAlbum>(raw.clone()) {
                        albums.push(map_album_brief(&a));
                    }
                }
            }
        }

        let mut labels = Vec::new();
        for album in result["albums"].as_array().into_iter().flatten() {
            for label in album["labels"].as_array().into_iter().flatten() {
                if let Some(name) = label.as_str().or_else(|| label["name"].as_str()) {
                    if !labels.iter().any(|v| v == name) {
                        labels.push(name.to_owned());
                    }
                }
            }
        }

        let mut clips = result["clips"].as_array().cloned().unwrap_or_default();
        if clips.is_empty() {
            let ids = result["popularTracks"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|track| track["clipIds"].as_array().into_iter().flatten())
                .filter_map(|id| val_to_id(id).parse::<u64>().ok())
                .take(24)
                .map(|n| n.to_string())
                .collect::<Vec<_>>();
            if !ids.is_empty() {
                if let Ok(rows) = self
                    .get_result(&format!("/clips?clipIds={}", ids.join(",")))
                    .await
                {
                    clips = rows.as_array().cloned().unwrap_or_default();
                }
            }
        }
        Ok(ArtistPageDto {
            clips,
            donation: artist.get("donationInfo").cloned(),
            labels,
            id: artist_id.to_string(),
            name,
            cover_url: img(cover.as_deref(), "400x400"),
            description,
            listeners,
            likes,
            tracks_count,
            albums_count,
            links,
            genres,
            tracks,
            albums,
            covers,
        })
    }
}
