use super::*;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MixTarget {
    Genres,
    AllGenres,
    Genre(String),
    Group(String),
    Tag(String),
    Meta(String),
}

#[derive(Clone)]
pub struct Mix {
    pub title: String,
    pub cover: Option<String>,
    pub target: MixTarget,
}

fn parse_mixes(block: &Value) -> Vec<Mix> {
    let mut list = Vec::new();
    for item in block["items"].as_array().into_iter().flatten() {
        let d = &item["data"];
        let Some(link) = d["action"]["deeplink"].as_str() else {
            continue;
        };
        let Some(title) = d["title"].as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        let target = if let Some(tag) = link.strip_prefix("yandexmusic://tag/") {
            MixTarget::Tag(tag.into())
        } else if link == "yandexmusic://metatags/genres" {
            MixTarget::Genres
        } else if let Some(group) = d["action"]["weblink"]
            .as_str()
            .and_then(|v| v.strip_prefix("/landing/"))
        {
            MixTarget::Group(group.into())
        } else {
            continue;
        };
        let cover =
            img(d["covers"][0].as_str(), "300x300").filter(|url| url.starts_with("https://"));
        list.push(Mix {
            title: title.into(),
            cover,
            target,
        });
    }
    if !list.iter().any(|m| m.target == MixTarget::Genres) {
        list.push(Mix {
            title: "Жанры".into(),
            cover: None,
            target: MixTarget::Genres,
        });
    }
    list
}

#[derive(Clone)]
pub struct MixSection {
    pub title: String,
    pub target: MixTarget,
}

pub struct MixPlaylist {
    pub playlist: PlaylistDto,
    pub likes: Option<u64>,
}

fn sections(doc: &Value) -> Vec<MixSection> {
    let mut rows = Vec::new();
    for block in doc["blocks"].as_array().into_iter().flatten() {
        let blocks = if block["type"] == "TABS" {
            block["data"]["tabs"][0]["blocks"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default()
        } else {
            std::slice::from_ref(block)
        };
        for b in blocks {
            let d = &b["data"];
            let Some(tag) = d["source"]["uri"]
                .as_str()
                .and_then(|v| v.strip_prefix("/landing-blocks/metatags/"))
                .and_then(|v| v.strip_suffix("/playlists"))
                .filter(|v| !v.is_empty() && !v.contains('/'))
            else {
                continue;
            };
            let title = d["title"].as_str().unwrap_or(tag);
            rows.push(MixSection {
                title: title.into(),
                target: MixTarget::Meta(tag.into()),
            });
        }
    }
    rows
}

fn playlists(result: &Value) -> Vec<MixPlaylist> {
    let data = result.get("result").unwrap_or(result);
    data.get("playlists")
        .or_else(|| data.get("items"))
        .unwrap_or(data)
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let item = row.get("data").unwrap_or(row);
            let p = item.get("playlist").unwrap_or(item);
            let playlist = catalog::search_playlist(p)?;
            Some(MixPlaylist {
                playlist,
                likes: p["likesCount"]
                    .as_u64()
                    .or_else(|| item["likesCount"].as_u64()),
            })
        })
        .collect()
}

impl Yandex {
    pub async fn mixes(&self) -> Vec<Mix> {
        let doc = self
            .get_document("/landing/block/mixes")
            .await
            .unwrap_or_default();
        parse_mixes(doc.get("result").unwrap_or(&doc))
    }

    pub async fn mix_sections(&self, target: MixTarget) -> Result<Vec<MixSection>, String> {
        let id = match &target {
            MixTarget::Genres => "music_genres".into(),
            MixTarget::Group(id) => id.clone(),
            MixTarget::Genre(tag) => format!("tag_{tag}"),
            _ => {
                return Ok(vec![MixSection {
                    title: String::new(),
                    target,
                }])
            }
        };
        let page = self
            .get_document(&format!("/landing/skeleton/{}", urlencode(&id)))
            .await;
        if let MixTarget::Genre(tag) = &target {
            let rows = page
                .as_ref()
                .ok()
                .map(|doc| sections(doc.get("result").unwrap_or(doc)))
                .unwrap_or_default();
            if rows.is_empty() {
                return Ok(vec![MixSection {
                    title: String::new(),
                    target: MixTarget::Meta(tag.clone()),
                }]);
            }
            return Ok(rows);
        }
        let doc = page?;
        let rows = sections(doc.get("result").unwrap_or(&doc));
        if rows.is_empty() {
            return Err("В разделе пока нет подборок".into());
        }
        Ok(rows)
    }

    pub async fn mix_playlists(&self, target: MixTarget) -> Result<Vec<MixPlaylist>, String> {
        let result = match target {
            MixTarget::Meta(tag) => {
                let tag = urlencode(&tag);
                let mut all = Vec::new();
                let mut offset = 0;
                let mut seen = std::collections::HashSet::new();
                loop {
                    let page=self.get_result(&format!("/metatags/{tag}/playlists?withLikesCount=true&limit=50&offset={offset}")).await?;
                    let count = page["playlists"].as_array().map_or(0, Vec::len);
                    let before = all.len();
                    all.extend(
                        playlists(&page).into_iter().filter(|item| {
                            seen.insert((item.playlist.owner_uid, item.playlist.kind))
                        }),
                    );
                    offset += count;
                    if all.len() == before
                        || offset >= page["pager"]["total"].as_u64().unwrap_or_default() as usize
                    {
                        break;
                    }
                }
                return Ok(all);
            }
            MixTarget::Tag(tag) => {
                let ids = self
                    .get_result(&format!("/tags/{}/playlist-ids", urlencode(&tag)))
                    .await?;
                let params: Vec<_> = ids["ids"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| {
                        Some((
                            "playlist-ids",
                            format!("{}:{}", v["uid"].as_i64()?, v["kind"].as_i64()?),
                        ))
                    })
                    .collect();
                if params.is_empty() {
                    return Ok(vec![]);
                }
                self.post_form("/playlists/list", &params).await?
            }
            _ => return Err("Выбери подборку".into()),
        };
        Ok(playlists(&result))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn seasonal_and_group_links_are_resolved_by_id() {
        let block = json!({"items":[{"data":{"title":"Весна","covers":["avatars.yandex.net/a/%%"],"action":{"deeplink":"yandexmusic://tag/spring"}}},{"data":{"title":"Эпохи","action":{"deeplink":"yandexmusic://metatags/epochs","weblink":"/landing/music_epochs"}}}]});
        let m = parse_mixes(&block);
        assert_eq!(
            m[0].cover.as_deref(),
            Some("https://avatars.yandex.net/a/300x300")
        );
        assert_eq!(m[0].target, MixTarget::Tag("spring".into()));
        assert_eq!(m[1].target, MixTarget::Group("music_epochs".into()));
        assert_eq!(m[2].target, MixTarget::Genres);
    }
    #[test]
    fn playlist_rows_preserve_order_and_ids() {
        let doc = json!({"blocks":[{"type":"TABS","data":{"tabs":[{"blocks":[{"data":{"title":"Фонк","source":{"uri":"/landing-blocks/metatags/phonkgenre/playlists"}}},{"data":{"source":{"uri":"/landing-blocks/metatags/rock/albums"}}},{"data":{"title":"Русский рок","source":{"uri":"/landing-blocks/metatags/rusrock/playlists"}}}]}]}}]});
        let rows = sections(&doc);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].target, MixTarget::Meta("phonkgenre".into()));
        assert_eq!(rows[1].title, "Русский рок");
        let p = playlists(
            &json!({"items":[{"data":{"title":"Рок","uid":123,"kind":1,"likesCount":2076}}]}),
        );
        assert_eq!(p[0].likes, Some(2076));
    }
}
