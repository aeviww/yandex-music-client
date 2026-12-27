use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum LibrarySource {
    #[default]
    All,
    Liked,
    Playlist(i64),
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum LibrarySort {
    #[default]
    Title,
    Artist,
    Shortest,
    Longest,
}

const SORTS: [(LibrarySort, &str); 4] = [
    (LibrarySort::Title, "По названию"),
    (LibrarySort::Artist, "По исполнителю"),
    (LibrarySort::Shortest, "Сначала короткие"),
    (LibrarySort::Longest, "Сначала длинные"),
];

pub(crate) struct LibraryFilters {
    source: LibrarySource,
    artist: String,
    artist_query: String,
    min_minutes: u8,
    max_minutes: u8,
    only_liked: bool,
    sort: LibrarySort,
}

impl Default for LibraryFilters {
    fn default() -> Self {
        Self {
            source: LibrarySource::All,
            artist: String::new(),
            artist_query: String::new(),
            min_minutes: 0,
            max_minutes: 20,
            only_liked: false,
            sort: LibrarySort::Title,
        }
    }
}

#[derive(Default)]
pub(crate) struct LibraryIndex {
    sources: Vec<(i64, String)>,
    membership: HashMap<String, Vec<i64>>,
    artists: Vec<String>,
    liked: HashSet<String>,
}

fn track_key(id: &str) -> &str {
    id.split(':').next().unwrap_or(id)
}

impl LibraryIndex {
    pub(crate) fn set_sources(&mut self, lists: &[PlaylistDto]) {
        self.sources = lists
            .iter()
            .map(|list| (list.kind, list.title.clone()))
            .collect();
        self.sources
            .sort_by_cached_key(|(_, title)| title.to_lowercase());
    }

    pub(crate) fn set_liked(&mut self, ids: &[String]) {
        self.liked = ids.iter().map(|id| track_key(id).to_owned()).collect();
    }

    pub(crate) fn set_track_liked(&mut self, id: &str, liked: bool) {
        let key = track_key(id);
        if liked {
            self.liked.insert(key.into());
        } else {
            self.liked.remove(key);
        }
    }

    pub(crate) fn add_playlist(&mut self, kind: i64, tracks: &[String]) {
        for id in tracks {
            let sources = self.membership.entry(track_key(id).to_owned()).or_default();
            if !sources.contains(&kind) {
                sources.push(kind);
            }
        }
    }

    pub(crate) fn replace_playlist(&mut self, kind: i64, tracks: &[TrackDto]) {
        self.membership.retain(|_, sources| {
            sources.retain(|source| *source != kind);
            !sources.is_empty()
        });
        for track in tracks {
            self.membership
                .entry(track_key(&track.id).to_owned())
                .or_default()
                .push(kind);
        }
    }

    pub(crate) fn set_artists(&mut self, tracks: &[TrackDto]) {
        self.artists = tracks
            .iter()
            .flat_map(|track| &track.artists)
            .map(|artist| artist.name.as_str())
            .filter(|name| !name.is_empty())
            .collect::<HashSet<_>>()
            .into_iter()
            .map(str::to_owned)
            .collect();
        self.artists.sort_by_cached_key(|name| name.to_lowercase());
    }

    fn source_name(&self, source: LibrarySource) -> &str {
        match source {
            LibrarySource::All => "Все источники",
            LibrarySource::Liked => "Мне нравится",
            LibrarySource::Playlist(kind) => self
                .sources
                .iter()
                .find_map(|(id, name)| (*id == kind).then_some(name.as_str()))
                .unwrap_or("Плейлист"),
        }
    }

    fn results(&self, tracks: &[TrackDto], search: &str, filters: &LibraryFilters) -> Vec<usize> {
        let terms: Vec<_> = search.split_whitespace().map(str::to_lowercase).collect();
        let lower = i64::from(filters.min_minutes) * 60_000;
        let upper = if filters.max_minutes >= 20 {
            i64::MAX
        } else {
            i64::from(filters.max_minutes) * 60_000
        };
        let mut rows: Vec<_> = tracks
            .iter()
            .enumerate()
            .filter(|(_, track)| {
                let key = track_key(&track.id);
                let is_liked = self.liked.contains(key);
                let sources = self.membership.get(key);
                let from_source = match filters.source {
                    LibrarySource::All => is_liked || sources.is_some(),
                    LibrarySource::Liked => is_liked,
                    LibrarySource::Playlist(kind) => {
                        sources.is_some_and(|sources| sources.contains(&kind))
                    }
                };
                if !from_source || (filters.only_liked && !is_liked) {
                    return false;
                }
                if !filters.artist.is_empty()
                    && !track
                        .artists
                        .iter()
                        .any(|artist| artist.name == filters.artist)
                {
                    return false;
                }
                if let Some(duration) = track.duration_ms.filter(|ms| *ms > 0) {
                    if !(lower..=upper).contains(&duration) {
                        return false;
                    }
                }
                if terms.is_empty() {
                    return true;
                }
                let search = format!(
                    "{} {} {}",
                    track.title,
                    artist(track),
                    track.album_title.as_deref().unwrap_or("")
                )
                .to_lowercase();
                terms.iter().all(|word| search.contains(word))
            })
            .map(|(index, _)| index)
            .collect();
        match filters.sort {
            LibrarySort::Title => {
                rows.sort_by_cached_key(|&index| tracks[index].title.to_lowercase())
            }
            LibrarySort::Artist => rows.sort_by_cached_key(|&index| {
                let track = &tracks[index];
                (artist(track).to_lowercase(), track.title.to_lowercase())
            }),
            LibrarySort::Shortest => {
                rows.sort_by_key(|&index| tracks[index].duration_ms.unwrap_or(0))
            }
            LibrarySort::Longest => {
                rows.sort_by_key(|&index| std::cmp::Reverse(tracks[index].duration_ms.unwrap_or(0)))
            }
        }
        rows
    }
}

impl App {
    pub(super) fn library_page(&mut self, ui: &mut Ui) {
        let refresh = search_and_refresh(
            ui,
            &mut self.filter,
            "\u{e001} Название, исполнитель или альбом…",
            self.loading,
            true,
        );
        if refresh {
            let title = self.content.title.clone();
            let query = self.filter.clone();
            self.load(Page::Library, &title);
            self.filter = query;
            return;
        }
        if self.loading {
            ui.add_space(12.);
            self.tracks_skeleton(ui);
            return;
        }
        let index = &self.content.library;
        let filters = &mut self.view.library_filters;
        if let LibrarySource::Playlist(kind) = filters.source {
            if !index.sources.iter().any(|(id, _)| *id == kind) {
                filters.source = LibrarySource::All;
            }
        }
        if !filters.artist.is_empty() && !index.artists.contains(&filters.artist) {
            filters.artist.clear();
        }
        ui.add_space(8.);
        let panel_width = ui.available_width();
        egui::Frame::new()
            .fill(surface())
            .corner_radius(10.)
            .inner_margin(10)
            .stroke(Stroke::new(1_f32, divider()))
            .show(ui, |ui| {
                ui.set_width((panel_width - 22.).max(60.));
                ui.spacing_mut().item_spacing = vec2(8., 7.);
                ui.spacing_mut().interact_size.y = 31.;
                ui.spacing_mut().button_padding = vec2(9., 5.);
                ui.horizontal_wrapped(|ui| {
                    let source_name = index.source_name(filters.source);
                    egui::ComboBox::from_id_salt("library-source")
                        .width(150.)
                        .selected_text(source_name)
                        .truncate()
                        .show_ui(ui, |ui| {
                            for source in [LibrarySource::All, LibrarySource::Liked] {
                                ui.selectable_value(
                                    &mut filters.source,
                                    source,
                                    index.source_name(source),
                                );
                            }
                            for (kind, name) in &index.sources {
                                ui.selectable_value(
                                    &mut filters.source,
                                    LibrarySource::Playlist(*kind),
                                    name,
                                );
                            }
                        });
                    let artist_name = if filters.artist.is_empty() {
                        "Все исполнители"
                    } else {
                        &filters.artist
                    };
                    egui::ComboBox::from_id_salt("library-artist")
                        .width(150.)
                        .selected_text(artist_name)
                        .truncate()
                        .show_ui(ui, |ui| {
                            ui.add(
                                TextEdit::singleline(&mut filters.artist_query)
                                    .hint_text("Найти исполнителя"),
                            );
                            if ui
                                .selectable_label(filters.artist.is_empty(), "Все исполнители")
                                .clicked()
                            {
                                filters.artist.clear();
                            }
                            let query = filters.artist_query.trim().to_lowercase();
                            for name in index
                                .artists
                                .iter()
                                .filter(|name| name.to_lowercase().contains(&query))
                                .take(250)
                            {
                                if ui.selectable_label(filters.artist == *name, name).clicked() {
                                    filters.artist.clone_from(name);
                                }
                            }
                        });
                    egui::ComboBox::from_id_salt("library-sort")
                        .width(135.)
                        .selected_text(
                            SORTS
                                .iter()
                                .find(|(sort, _)| *sort == filters.sort)
                                .unwrap()
                                .1,
                        )
                        .show_ui(ui, |ui| {
                            for (sort, title) in SORTS {
                                ui.selectable_value(&mut filters.sort, sort, title);
                            }
                        });
                    if pill(ui, "Только любимые", filters.only_liked) {
                        filters.only_liked = !filters.only_liked;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    label(ui, "Длительность", 12., false, ink_dim());
                    ui.add(
                        DragValue::new(&mut filters.min_minutes)
                            .range(0..=filters.max_minutes)
                            .prefix("от "),
                    );
                    ui.add(
                        DragValue::new(&mut filters.max_minutes)
                            .range(filters.min_minutes..=20)
                            .custom_formatter(|value, _| {
                                if value >= 20. {
                                    "до ∞".into()
                                } else {
                                    format!("до {value:.0}")
                                }
                            }),
                    );
                    label(ui, "мин", 12., false, ink_dim());
                    if pill(ui, "Сбросить", false) {
                        *filters = Default::default();
                        self.filter.clear();
                    }
                });
            });
        ui.add_space(6.);
        let rows = index.results(&self.content.tracks, &self.filter, filters);
        if !self.loading {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 16.;
                label(
                    ui,
                    format!("Найдено треков · {}", rows.len()),
                    12.,
                    false,
                    ink_dim(),
                );
                if !rows.is_empty()
                    && outline_button(ui, &format!("{PLAY_FILL}  Слушать найденное"), 168.)
                {
                    self.play_library_results(&rows, 0);
                }
            });
            ui.add_space(6.);
        }
        self.rows_indexed(ui, &rows);
    }

    pub(super) fn play_library_results(&mut self, rows: &[usize], first: usize) {
        self.player.queue = rows
            .iter()
            .map(|&index| self.content.tracks[index].clone())
            .collect();
        self.player.wave = None;
        self.player.fetching = false;
        self.play(first);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_library_filters_and_sorts_the_matching_tracks() {
        let track = |id: &str, name: &str, artist: &str, minutes: i64| TrackDto {
            id: id.into(),
            title: name.into(),
            album_title: Some("Сборник".into()),
            artists: vec![ArtistDto {
                id: artist.into(),
                name: artist.into(),
                cover_url: None,
            }],
            duration_ms: Some(minutes * 60_000),
            ..Default::default()
        };
        let tracks = [
            track("10", "Море", "Группа", 2),
            track("20", "Река", "Группа", 4),
            track("30", "Озеро", "Солист", 6),
            track("40", "Пруд", "Группа", 6),
        ];
        let mut library = LibraryIndex::default();
        library.set_liked(&["10".into(), "20".into(), "30".into(), "40".into()]);
        library.add_playlist(1, &["10:300".into(), "20".into(), "30".into()]);
        let mut filters = LibraryFilters {
            source: LibrarySource::Playlist(1),
            artist: "Группа".into(),
            min_minutes: 2,
            max_minutes: 6,
            only_liked: true,
            sort: LibrarySort::Longest,
            ..Default::default()
        };
        assert_eq!(library.results(&tracks, "группа сборник", &filters), [1, 0]);
        filters.min_minutes = 3;
        assert_eq!(library.results(&tracks, "сборник", &filters), [1]);
        library.replace_playlist(1, &tracks[2..]);
        assert_eq!(library.results(&tracks, "", &filters), [3]);
        library.set_track_liked("40:300", false);
        assert!(library.results(&tracks, "", &filters).is_empty());
    }
}
