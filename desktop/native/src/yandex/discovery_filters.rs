use super::*;
use serde_json::Value;
use std::collections::HashSet;

#[derive(Clone)]
pub struct Genre {
    pub seed: String,
    pub title: String,
    pub color: String,
    pub subgenre: bool,
}

pub struct TrackTopic {
    pub title: String,
    pub tracks: HashSet<String>,
}

impl Yandex {
    pub async fn genres(&self) -> Result<Vec<Genre>, String> {
        let data = self.get_result("/genres").await?;
        let genres = parse_genres(&data);
        if genres.is_empty() {
            return Err("Каталог жанров пуст".into());
        }
        Ok(genres)
    }

    pub async fn track_topics(&self, ids: Vec<String>) -> Result<Vec<TrackTopic>, String> {
        let data = self
            .post_document("/filters/tracks", serde_json::json!({"trackIds":ids}))
            .await?;
        // The live endpoint also returns filters without the documented result wrapper.
        let data = data.get("result").unwrap_or(&data);
        if !matches!(data.get("filters"), Some(Value::Array(_) | Value::Null)) {
            return Err("Не удалось прочитать темы".into());
        }
        Ok(parse_topics(data))
    }
}

fn parse_genres(data: &Value) -> Vec<Genre> {
    let roots = data.as_array().map(Vec::as_slice).unwrap_or_default();
    let children = roots
        .iter()
        .flat_map(|g| g["subGenres"].as_array().into_iter().flatten());
    let mut seen = HashSet::new();
    roots
        .iter()
        .map(|g| (g, false))
        .chain(children.map(|g| (g, true)))
        .filter_map(|(g, subgenre)| {
            let id = g["id"].as_str()?.trim();
            let title = g["titles"]["ru"]["title"]
                .as_str()
                .or_else(|| g["title"].as_str())?
                .trim();
            if id.is_empty()
                || title.is_empty()
                || !g["radioIcon"].is_object()
                || (!subgenre && g["showInMenu"] == false)
                || !id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
                || !seen.insert(id)
            {
                return None;
            }
            Some(Genre {
                seed: format!("genre:{id}"),
                title: title.into(),
                color: g["color"].as_str().unwrap_or_default().into(),
                subgenre,
            })
        })
        .collect()
}

fn parse_topics(data: &Value) -> Vec<TrackTopic> {
    let mut topics: Vec<TrackTopic> = Vec::new();
    for item in data["filters"].as_array().into_iter().flatten() {
        let Some(title) = item["name"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let tracks: HashSet<_> = item["tracks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|t| t.is_string() || t.is_number())
            .map(val_to_id)
            .filter(|t| !t.is_empty())
            .collect();
        if tracks.is_empty() {
            continue;
        }
        if let Some(topic) = topics.iter_mut().find(|t| t.title == title) {
            topic.tracks.extend(tracks)
        } else {
            topics.push(TrackTopic {
                title: title.into(),
                tracks,
            })
        }
    }
    topics
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn genre_uses_radio_id_including_subgenres() {
        let g = parse_genres(
            &json!([{"id":"metal","title":"Metal","titles":{"ru":{"title":"Метал"}},"radioIcon":{},"subGenres":[{"id":"doommetal","title":"Дум","radioIcon":{}}]},{"id":"bad","title":"Нет радио"},{"id":"metal","title":"Дубль","radioIcon":{}}]),
        );
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].seed, "genre:metal");
        assert_eq!(g[0].title, "Метал");
        assert_eq!(g[1].seed, "genre:doommetal");
        assert!(g[1].subgenre);
    }
    #[test]
    fn short_or_partial_collection() {
        assert!(parse_topics(&json!({"filters":null})).is_empty());
        let topics = parse_topics(
            &json!({"filters":[{"name":"Рок","tracks":["1",1]},{"name":"Рок","tracks":["2"]},{"name":"Поп","tracks":null}]}),
        );
        assert_eq!(topics.len(), 1);
        assert_eq!(topics[0].tracks.len(), 2);
    }
}
