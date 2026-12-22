use crate::network::CheckedRequest;

// A local, conservative Cyrillic check avoids sending already-Russian lyrics
// to the translation service. Mixed-language lines remain eligible.
fn russian_letter(c: char) -> bool {
    matches!(c, 'а'..='я' | 'ё')
}
fn other_cyrillic(text: &str) -> bool {
    text.chars()
        .flat_map(char::to_lowercase)
        .any(|c| ('Ѐ'..='ԯ').contains(&c) && c.is_alphabetic() && !russian_letter(c))
}
fn skip_line(target: usize, text: &str, mixed_cyrillic: bool) -> bool {
    let mut letters = text
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphabetic())
        .peekable();
    if letters.peek().is_none() {
        return true;
    }
    if target != 0 || !letters.all(russian_letter) {
        return false;
    }
    !mixed_cyrillic || text.to_lowercase().contains(['ы', 'ё', 'э'])
}
fn different_translation(original: &str, translated: &str) -> String {
    let translated = translated.trim();
    if translated.is_empty() || original.trim().to_lowercase() == translated.to_lowercase() {
        String::new()
    } else {
        translated.to_owned()
    }
}

pub async fn lines(target: usize, original: Vec<String>) -> Result<Vec<String>, String> {
    let lang = match target {
        1 => "en",
        2 => "uk",
        _ => "ru",
    };
    let mut out = vec![String::new(); original.len()];
    let mut batches = Vec::new();
    let mut unique = std::collections::HashMap::new();
    let mut batch = Vec::new();
    let mut bytes = 0;
    let mixed_cyrillic = original.iter().any(|text| other_cyrillic(text));
    for (i, text) in original.iter().enumerate() {
        if skip_line(target, text, mixed_cyrillic) || unique.contains_key(text) {
            continue;
        }
        unique.insert(text, i);
        if !batch.is_empty() && bytes + text.len() > 1100 {
            batches.push(std::mem::take(&mut batch));
            bytes = 0;
        }
        bytes += text.len() + 1;
        batch.push(i);
    }
    if !batch.is_empty() {
        batches.push(batch)
    }
    if batches.is_empty() {
        return Ok(out);
    }
    let client = crate::network::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| e.to_string())?;
    while let Some(mut batch) = batches.pop() {
        let q = batch
            .iter()
            .map(|&i| original[i].trim())
            .collect::<Vec<_>>()
            .join("\n");
        let data: serde_json::Value = client
            .get("https://translate.googleapis.com/translate_a/single")
            .query(&[
                ("client", "gtx"),
                ("sl", "auto"),
                ("tl", lang),
                ("dt", "t"),
                ("q", q.as_str()),
            ])
            .send_checked("Перевод текста песни")
            .await
            .map_err(|_| "Перевод недоступен")?
            .json()
            .await
            .map_err(|_| "Ошибка перевода")?;
        let translated = data[0]
            .as_array()
            .ok_or("Нет перевода")?
            .iter()
            .filter_map(|v| v[0].as_str())
            .collect::<String>();
        if batch.len() == 1 {
            out[batch[0]] = different_translation(&original[batch[0]], &translated);
        } else if translated.trim().lines().count() != batch.len() {
            batches.push(batch.split_off(batch.len() / 2));
            batches.push(batch);
        } else {
            for (i, line) in batch.into_iter().zip(translated.trim().lines()) {
                out[i] = different_translation(&original[i], line);
            }
        }
    }
    for (i, text) in original.iter().enumerate() {
        if let Some(&j) = unique.get(text) {
            if i != j {
                out[i] = out[j].clone();
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn russian_lyrics_need_no_network() {
        let lyrics = vec!["Ухожу из дома".to_owned(), "Я уже не вернусь".to_owned()];
        assert_eq!(lines(0, lyrics).await.unwrap(), ["", ""]);
    }
    #[test]
    fn mixed_language_and_other_targets_are_not_skipped() {
        assert!(!skip_line(0, "Hello, мир!", false));
        assert!(!skip_line(1, "Привет", false));
        assert!(other_cyrillic("Моє серце"));
        assert!(!skip_line(0, "Моє серце", true));
        assert_eq!(different_translation("Hello", "hello"), "");
    }
}
