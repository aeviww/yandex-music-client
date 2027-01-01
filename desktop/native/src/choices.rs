//! Answers to questions the app asks once. They live in their own small file, because
//! `native.json` is rewritten as a whole while music plays: another running copy of mashiro,
//! possibly an older one, would put its own answers back.
use crate::{prefs_path, social::Consent, updates, Prefs};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Choices {
    updates: Option<updates::Preferences>,
    analytics: Option<bool>,
    social: HashMap<String, Consent>,
}

fn path() -> Option<PathBuf> {
    Some(prefs_path()?.with_file_name("choices.json"))
}

impl Choices {
    pub(crate) fn of(prefs: &Prefs) -> Self {
        Self {
            updates: prefs.updates.automatic.is_some().then(|| prefs.updates.clone()),
            analytics: prefs.analytics.consent,
            social: prefs.social.clone(),
        }
    }

    pub(crate) fn load() -> Self {
        path()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Only given answers replace the settings: a missing one means the question was not asked.
    pub(crate) fn restore(&self, prefs: &mut Prefs) {
        if let Some(updates) = &self.updates {
            prefs.updates = updates.clone();
        }
        if self.analytics.is_some() {
            prefs.analytics.consent = self.analytics;
        }
        if !self.social.is_empty() {
            prefs.social = self.social.clone();
        }
    }

    pub(crate) fn save(&self) -> Result<(), String> {
        let path = path().ok_or("Не найдена папка настроек mashiro")?;
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        crate::preferences::replace_file(&path, &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_survive_a_settings_file_written_by_another_copy() {
        let mut mine = Prefs::default();
        mine.updates.automatic = Some(true);
        mine.analytics.consent = Some(false);
        mine.social.insert("7".into(), Consent { answered: true, online: true, ..Default::default() });
        let saved = serde_json::to_vec(&Choices::of(&mine)).unwrap();

        let mut other = Prefs::default();
        other.updates.automatic = None;
        serde_json::from_slice::<Choices>(&saved).unwrap().restore(&mut other);
        assert_eq!(other.updates.automatic, Some(true));
        assert_eq!(other.analytics.consent, Some(false));
        assert!(other.social["7"].online);
    }

    #[test]
    fn missing_answers_keep_the_settings() {
        let mut prefs = Prefs::default();
        prefs.updates.automatic = Some(false);
        prefs.analytics.consent = Some(true);
        Choices::default().restore(&mut prefs);
        assert_eq!(prefs.updates.automatic, Some(false));
        assert_eq!(prefs.analytics.consent, Some(true));
        assert!(Choices::of(&Prefs::default()) == Choices::default());
    }
}
