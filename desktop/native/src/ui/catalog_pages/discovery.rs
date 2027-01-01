use super::*;
use crate::ui::pins::SidebarPin;

fn normalized(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .replace('ё', "е")
        .replace("металл", "метал")
}

fn filtered_rows(content: &Content, query: &str) -> Vec<usize> {
    let active: Vec<_> = content
        .topics
        .iter()
        .filter(|t| content.topic_selection.contains(&t.title))
        .collect();
    let mut ids = track_list::matching_rows(&content.tracks, query, usize::MAX);
    if !active.is_empty() {
        ids.retain(|&i| {
            active
                .iter()
                .all(|t| t.tracks.contains(&content.tracks[i].id))
        });
    }
    ids
}

fn topic_chip(ui: &mut Ui, title: &str, selected: bool, accent: Color32) -> bool {
    let response = ui.add(
        Button::new(RichText::new(title).font(font(13., true)).color(ink()))
            .min_size(vec2(0., 34.))
            .corner_radius(17)
            .fill(if selected {
                Color32::TRANSPARENT
            } else {
                surface_hover()
            })
            .stroke(if selected {
                Stroke::new(1.5_f32, accent)
            } else {
                Stroke::NONE
            }),
    );
    response.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            title,
        )
    });
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.),
            19.,
            Stroke::new(1.0_f32, accent),
            StrokeKind::Outside,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

impl App {
    pub(crate) fn request_genres(&mut self) {
        self.view.genres_loading = true;
        self.view.genres_error = None;
        let api = self.api.clone();
        let auth = self.auth_rev;
        self.task(async move { api.genres().await }, move |a, r| {
            a.view.genres_loading = false;
            if a.auth_rev != auth {
                return;
            }
            match r {
                Ok(g) => a.view.genre_catalog = g,
                Err(e) => a.view.genres_error = Some(e),
            }
        });
    }

    pub(crate) fn request_topics(&mut self) {
        if self.content.tracks.is_empty() || self.content.topics_loading {
            return;
        }
        self.content.topics_loading = true;
        self.content.topics_failed = false;
        let ids = self.content.tracks.iter().map(|t| t.id.clone()).collect();
        let api = self.api.clone();
        let rev = self.rev;
        self.task(async move { api.track_topics(ids).await }, move |a, r| {
            if a.rev != rev || a.page != Page::Liked {
                return;
            }
            a.content.topics_loading = false;
            match r {
                Ok(topics) => {
                    a.content
                        .topic_selection
                        .retain(|title| topics.iter().any(|topic| &topic.title == title));
                    a.content.topics = topics;
                }
                Err(_) => a.content.topics_failed = true,
            }
        });
    }

    pub(super) fn liked_rows(&self) -> Vec<usize> {
        filtered_rows(&self.content, &self.filter)
    }

    pub(super) fn liked_filters(&mut self, ui: &mut Ui) {
        let accent = self.accent();
        let show_reset = !self.filter.is_empty();
        ui.horizontal(|ui| {
            let reserved = if show_reset {
                90. + ui.spacing().item_spacing.x
            } else {
                0.
            };
            let w = (ui.available_width() - reserved).max(60.);
            field(
                ui,
                &mut self.filter,
                "\u{e001}   Найти в «Мне нравится»",
                w,
                false,
            );
            if show_reset && outline_button(ui, "Сбросить", 90.) {
                self.filter.clear();
                self.content.topic_selection.clear();
            }
        });
        ui.add_space(10.);
        let retry = ui
            .horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(7., 7.);
                ui.spacing_mut().button_padding = vec2(14., 4.);
                if topic_chip(ui, "Всё", self.content.topic_selection.is_empty(), accent) {
                    self.content.topic_selection.clear();
                }
                for topic in &self.content.topics {
                    let selected = self.content.topic_selection.contains(&topic.title);
                    if topic_chip(ui, &topic.title, selected, accent) {
                        if selected {
                            self.content.topic_selection.remove(&topic.title);
                        } else {
                            self.content.topic_selection.insert(topic.title.clone());
                        }
                    }
                }
                if self.content.topics_loading {
                    ui.spinner();
                }
                self.content.topics_failed && outline_button(ui, "Загрузить темы снова", 156.)
            })
            .inner;
        if retry {
            self.request_topics();
        }
        ui.add_space(10.);
        let rows = self.liked_rows();
        if rows.len() != self.content.tracks.len() {
            let status = if rows.is_empty() {
                "Ничего не найдено".into()
            } else {
                format!("Найдено {} из {}", rows.len(), self.content.tracks.len())
            };
            label(ui, status, 13., false, ink_dim());
            if rows.is_empty() {
                return;
            }
        }
        self.rows_indexed(ui, &rows);
    }

    pub(super) fn genre_picker(&mut self, ui: &mut Ui) {
        if self.view.genres_loading {
            label(ui, "Загружаем жанры…", 13., false, ink_dim());
            return;
        }
        if let Some(error) = self.view.genres_error.clone() {
            ui.horizontal_wrapped(|ui| {
                label(
                    ui,
                    format!("Жанры недоступны · {error}"),
                    12.,
                    false,
                    ink_dim(),
                );
                if pill(ui, "Повторить", false) {
                    self.request_genres()
                }
            });
            return;
        }
        let query = normalized(&self.query);
        let matches: Vec<_> = self
            .view
            .genre_catalog
            .iter()
            .enumerate()
            .filter(|(_, g)| {
                query.is_empty()
                    || normalized(&g.title).contains(&query)
                    || g.seed.trim_start_matches("genre:").contains(&query)
            })
            .map(|(i, _)| i)
            .collect();
        if matches.is_empty() {
            return;
        }
        let width = ui.available_width();
        let cols = ((width + 10.) / 201.).floor().clamp(1., 5.) as usize;
        let cell = (width - 10. * (cols - 1) as f32) / cols as f32;
        let limit = if query.is_empty() { matches.len() } else { cols };
        ui.horizontal(|ui| {
            label(ui, "Жанры", 18., true, ink());
            if matches.len() > limit {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if pill(
                        ui,
                        if self.view.genres_expanded {
                            "Свернуть"
                        } else {
                            "Все жанры"
                        },
                        false,
                    ) {
                        self.view.genres_expanded = !self.view.genres_expanded;
                    }
                });
            }
        });
        ui.add_space(6.);
        let count = if self.view.genres_expanded {
            matches.len()
        } else {
            limit.min(matches.len())
        };
        let visible = &matches[..count];
        let split = visible.partition_point(|&i| !self.view.genre_catalog[i].subgenre);
        for (is_subgenre, group) in [(false, &visible[..split]), (true, &visible[split..])] {
            if is_subgenre && !group.is_empty() && split > 0 {
                label(ui, "Поджанры", 15., true, ink());
            }
            for row in group.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.;
                    for &index in row {
                        let genre = self.view.genre_catalog[index].clone();
                        self.genre_card(ui, &genre, cell);
                    }
                });
                if self.page != Page::Search {
                    return;
                }
            }
        }
        ui.add_space(16.);
    }

    fn genre_card(&mut self, ui: &mut Ui, g: &Genre, w: f32) {
        let pin = SidebarPin::genre(g);
        let pinned = self.has_sidebar_pin(&pin);
        let (r, _) = ui.allocate_exact_size(vec2(w, 60.), Sense::hover());
        let mut play = r;
        play.max.x -= 36.;
        let hit = ui
            .interact(play, ui.id().with(&g.seed), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let pin_rect = Rect::from_center_size(r.right_center() - vec2(19., 0.), Vec2::splat(32.));
        let toggle = ui
            .interact(pin_rect, hit.id.with("pin"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let p = ui.painter();
        let color = Color32::from_hex(&g.color).unwrap_or(self.accent());
        let base = if hit.hovered() {
            surface_hover()
        } else {
            surface()
        };
        p.rect_filled(r, studio::corners().cards, base.lerp_to_gamma(color, 0.16));
        let center = r.left_center() + vec2(30., 0.);
        p.circle_filled(center, 20., color);
        for size in [13., 16., 18.] {
            p.circle_stroke(center, size, (1., Color32::from_black_alpha(35)));
        }
        p.text(
            center,
            Align2::CENTER_CENTER,
            PLAY_FILL,
            font(14., false),
            accent_text(color),
        );
        let text = WidgetText::from(RichText::new(&g.title).font(font(14., true)).color(ink()))
            .into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                (w - 96.).max(1.),
                FontSelection::Default,
            );
        p.galley(
            r.left_center() + vec2(59., -text.size().y * 0.5),
            text,
            ink(),
        );
        p.text(
            pin_rect.center(),
            Align2::CENTER_CENTER,
            if pinned { PUSH_PIN_SLASH } else { PUSH_PIN },
            font(16., false),
            if pinned {
                self.accent()
            } else if toggle.hovered() {
                ink()
            } else {
                ink_dim()
            },
        );
        if toggle
            .on_hover_text(if pinned {
                "Открепить"
            } else {
                "Закрепить на панели"
            })
            .clicked()
        {
            self.toggle_sidebar_pin(pin.clone())
        }
        if hit.clicked() {
            self.open_station(g.seed.clone(), &g.title)
        }
        hit.on_hover_text(&g.title)
            .context_menu(|ui| self.sidebar_pin_menu(ui, pin));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intersect_topics_and_query_in_collection_order() {
        let mut c = Content::default();
        for (id, title) in [("9", "Море"), ("3", "Рок"), ("7", "Море"), ("1", "Сон")]
        {
            c.tracks.push(TrackDto {
                id: id.into(),
                title: title.into(),
                ..Default::default()
            });
        }
        for (title, ids) in [("Рок", ["9", "7", "1"]), ("Бодрое", ["7", "3", "9"])] {
            c.topics.push(TrackTopic {
                title: title.into(),
                tracks: ids.map(String::from).into(),
            });
            c.topic_selection.insert(title.into());
        }
        assert_eq!(filtered_rows(&c, " МОРЕ "), [0, 2]);
        assert!(filtered_rows(&c, "Рок").is_empty());
        c.topic_selection.clear();
        assert_eq!(filtered_rows(&c, "Рок"), [1]);
        assert_eq!(normalized("Металл"), normalized("Метал"));
    }

    #[test]
    fn liked_topic_chips_combine_and_all_clears_only_topics() {
        use egui::{epaint::Shape, Event, PointerButton, RawInput};

        let ctx = Context::default();
        crate::ui::style(&ctx);
        let logo = ctx.load_texture(
            "test-logo",
            ColorImage::new([1, 1], Color32::WHITE),
            Default::default(),
        );
        let (tx, rx) = std::sync::mpsc::channel();
        let mut app = App::from_prefs(ctx.clone(), Prefs::default(), logo, tx, rx);
        app.page = Page::Liked;
        app.filter = "море".into();
        app.content.tracks = [
            ("1", "Море"),
            ("2", "Море утром"),
            ("3", "Море ночью"),
            ("4", "Лес"),
        ]
        .map(|(id, title)| TrackDto {
            id: id.into(),
            title: title.into(),
            ..Default::default()
        })
        .into();
        app.content.topics = [("Рок", ["1", "2"]), ("Бодрое", ["2", "3"])]
            .map(|(title, ids)| TrackTopic {
                title: title.into(),
                tracks: ids.map(String::from).into(),
            })
            .into();

        let frame = |app: &mut App, events| {
            ctx.run(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| app.liked_filters(ui));
                },
            )
        };
        for (title, expected) in [
            ("Рок", &[0, 1][..]),
            ("Бодрое", &[1][..]),
            ("Всё", &[0, 1, 2][..]),
        ] {
            frame(&mut app, vec![]);
            let pos = frame(&mut app, vec![])
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    Shape::Text(label) if label.galley.text() == title => {
                        Some(label.pos + label.galley.size() / 2.)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing {title}"));
            for pressed in [true, false] {
                frame(
                    &mut app,
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                );
            }
            assert_eq!(app.liked_rows(), expected);
        }
        assert_eq!(app.filter, "море");
        assert!(app.content.topic_selection.is_empty());
    }
}
