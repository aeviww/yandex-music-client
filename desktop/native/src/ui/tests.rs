use super::*;

#[test]
fn header_search_keeps_compact_geometry() {
    let ctx = Context::default();
    style(&ctx);
    let mut query = "test".to_owned();
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 640.))),
            ..Default::default()
        },
        |ctx| {
            TopBottomPanel::top("header-test")
                .exact_height(64.)
                .frame(panel())
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        let r = field(ui, &mut query, "\u{e001}   Поиск", 480., false);
                        assert!(r.rect.height() <= 36.);
                        assert!((r.rect.center().y - 32.).abs() <= 3.);
                    });
                });
        },
    );
}
#[test]
fn home_shelves_render_at_narrow_and_wide_widths() {
    let ctx = Context::default();
    style(&ctx);
    let (tx, rx) = mpsc::channel();
    let logo = ctx.load_texture(
        "home-test",
        ColorImage::new([1, 1], ink()),
        Default::default(),
    );
    let mut app = App::from_prefs(ctx.clone(), Prefs::default(), logo, tx, rx);
    app.content.neuro = (0..3)
        .map(|i| NeuroItemDto {
            id: i.to_string(),
            title: format!("Станция {i}"),
            cover_url: None,
            color: Some("#445566".into()),
            text_color: Some("#ffffff".into()),
        })
        .collect();
    app.playlists = (0..12)
        .map(|i| PlaylistDto {
            kind: i,
            title: format!("Список {i}"),
            track_count: 12,
            cover_url: None,
            owner_uid: Some(1),
        })
        .collect();
    app.content.albums = (0..8)
        .map(|i| AlbumBriefDto {
            id: i.to_string(),
            title: format!("Релиз {i}"),
            artist: "Артист".into(),
            cover_url: None,
            year: Some(2026),
        })
        .collect();
    app.content.wheel = (0..9)
        .map(|i| WheelItemDto {
            id: i.to_string(),
            kind: "wave".into(),
            name: format!("Микс {i}"),
            description: None,
            cover_url: None,
            color: None,
            station: Some(format!("artist:{i}")),
            artists: Vec::new(),
        })
        .collect();
    app.prefs.stats = (0..5)
        .map(|i| Play {
            id: i.to_string(),
            title: format!("Запись {i}"),
            by: "Артист".into(),
            seconds: 42.,
            ..Default::default()
        })
        .collect();
    for width in [240., 360., 900.] {
        let frame = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 1300.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| app.home_page(ui));
            },
        );
        assert!(!frame.shapes.is_empty());
        if width == 900. {
            let text: Vec<_> = frame
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => Some((text.galley.text(), text.pos)),
                    _ => None,
                })
                .collect();
            let position = |title: &str| {
                text.iter()
                    .rev()
                    .find(|(value, _)| *value == title)
                    .unwrap_or_else(|| panic!("missing {title}"))
                    .1
            };
            let order = [
                "Плейлисты",
                "Новые релизы",
                "Миксы",
                "Нейромузыка",
                "Недавно слушали",
            ];
            for pair in order.windows(2) {
                assert!(position(pair[0]).y < position(pair[1]).y);
            }
            assert_eq!(
                text.iter()
                    .filter(|(t, _)| t.starts_with("Список "))
                    .count(),
                8
            );
            assert_eq!(
                text.iter().filter(|(t, _)| t.starts_with("Релиз ")).count(),
                5
            );
            assert_eq!(
                text.iter().filter(|(t, _)| t.starts_with("Микс ")).count(),
                8
            );
            assert!(position("Запись 4").x < position("Запись 3").x);
            assert_eq!(position("Запись 4").y, position("Запись 3").y);
            assert_eq!(position("Запись 2").y, position("Запись 1").y);
            assert!(!text.iter().any(|(title, _)| *title == "Запись 0"));
            assert_eq!(position("Станция 0").y, position("Станция 2").y);
        }
    }
}
#[test]
fn screens_render_without_credentials_or_web_runtime() {
    let ctx = Context::default();
    style(&ctx);
    let (tx, rx) = mpsc::channel();
    let logo = ctx.load_texture(
        "logo",
        pixels(image::load_from_memory(include_bytes!("../../icon.png")).unwrap()),
        Default::default(),
    );
    let mut app = App::from_prefs(ctx.clone(), Prefs::default(), logo, tx, rx);
    for width in [600., 880., 1200.] {
        for page in [
            None,
            Some(Page::Home),
            Some(Page::Search),
            Some(Page::Library),
            Some(Page::Collection),
            Some(Page::Queue),
            Some(Page::Pinned),
            Some(Page::Artist("1".into())),
            Some(Page::Album("1".into())),
            Some(Page::Playlist(1, 5)),
            Some(Page::Liked),
            Some(Page::Local),
            Some(Page::Stats),
            Some(Page::Wave),
            Some(Page::Lyrics),
            Some(Page::Settings),
        ] {
            app.view.drawer = width == 880.;
            app.view.create = matches!(page, Some(Page::Collection | Page::Queue));
            app.view.queue_playlist_tracks =
                (page == Some(Page::Queue)).then(|| vec![("1".into(), "2".into())]);
            app.prefs.width = 284.;
            app.prefs.padding = 56.;
            app.login = page.is_none();
            app.uid = if app.login || page == Some(Page::Local) {
                0
            } else {
                1
            };
            app.page = page.unwrap_or_default();
            if app.page == Page::Settings {
                app.view.section = match width as u32 {
                    600 => 2,
                    880 => 12,
                    _ => 13,
                };
                app.prefs.together.enabled = true;
            }
            app.content.tracks = vec![
                TrackDto {
                    id: "1".into(),
                    title: "Проверка".into(),
                    ..Default::default()
                };
                50
            ];
            app.player.queue = app.content.tracks.clone();
            app.view.lyrics_options = app.page == Page::Lyrics;
            if app.page == Page::Home && !app.login {
                app.view.queues.list = Some(vec![DeviceQueue {
                    id: "test".into(),
                    modified: "2026-03-25T18:00:00Z".into(),
                    context: Some(QueueContext {
                        description: Some("Длинное название очереди устройства".repeat(4)),
                    }),
                }]);
                ctx.memory_mut(|memory| memory.open_popup(queues::device_queues_popup_id()));
            } else {
                ctx.memory_mut(|memory| memory.close_popup());
            }
            let out = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 640.))),
                    ..Default::default()
                },
                |c| app.draw(c),
            );
            assert!(!out.shapes.is_empty());
        }
    }
    app.view.full_size = Some(vec2(1200., 760.));
    app.page = Page::Home;
    let frame = |size: Vec2| RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        ..Default::default()
    };
    let _ = ctx.run(frame(vec2(350., 140.)), |c| app.draw(c));
    app.view.full_size = None;
    let _ = ctx.run(frame(vec2(350., 140.)), |c| app.draw(c));
    for section in 0..12 {
        app.page = Page::Settings;
        app.view.section = section;
        let _ = ctx.run(frame(vec2(880., 560.)), |c| app.draw(c));
    }
    app.uid = 1; // Simulated signed-in navigation, no network requested.
    app.page = Page::Home;
    app.view.drawer = false;
    let mut keys = frame(vec2(1200., 760.));
    for key in [Key::Q, Key::R, Key::S, Key::M] {
        keys.events.push(Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
    let _ = ctx.run(keys, |c| app.draw(c));
    assert!(app.view.drawer && app.player.shuffle && app.player.muted);
    assert_eq!(app.player.repeat, 1);
    app.uid = 0;
    app.page = Page::Local;
    app.open(Page::Search, "Поиск");
    assert_eq!(app.page, Page::Local);
    app.load(Page::Settings, "Настройки");
    assert_eq!(app.page, Page::Local);
    app.open(Page::Lyrics, "Текст песни");
    assert_eq!(app.page, Page::Lyrics);
    assert!(app.error.is_empty());
}

#[test]
fn playlist_context_menu_exposes_track_actions() {
    let ctx = Context::default();
    style(&ctx);
    let (tx, rx) = mpsc::channel();
    let logo = ctx.load_texture("test", ColorImage::new([1, 1], ink()), Default::default());
    let mut app = App::from_prefs(ctx.clone(), Prefs::default(), logo, tx, rx);
    app.uid = 1;
    app.page = Page::Playlist(1, 5);
    app.content.tracks.push(TrackDto {
        id: "1".into(),
        title: "Трек".into(),
        album_id: Some("2".into()),
        ..Default::default()
    });
    let pos = pos2(370., 318.);
    let mut draw = |events| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420., 360.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ui.add_space(265.);
                    app.rows(ui);
                });
            },
        )
    };
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let _ = draw(vec![Event::PointerMoved(pos)]);
    let _ = draw(vec![button(true)]);
    let _ = draw(vec![button(false)]);
    let frame = draw(vec![]);
    let text: Vec<_> = frame
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => {
                let bounds = Rect::from_min_size(text.pos, text.galley.size());
                (shape.clip_rect.contains_rect(bounds)).then_some((text.galley.text(), text.pos.y))
            }
            _ => None,
        })
        .collect();
    for action in ["Нравится", "Плейлисты", "Волна и похожие", "Открыть релиз"]
    {
        assert!(
            text.iter().any(|(label, _)| label.contains(action)),
            "missing {action}"
        );
    }
    let y = |wanted| text.iter().find(|(label, _)| *label == wanted).unwrap().1;
    assert!((1. ..=32.).contains(&(y("Не нравится") - y("Нравится"))));
}

#[test]
fn lyrics_timing_is_serialized_per_song_and_shared_across_album_links() {
    let mut prefs = Prefs::default();
    prefs.delays.insert("12:100".into(), 300);
    prefs.set_lyric_delay("12:101", -200);
    prefs.set_lyric_delay("30", 600);
    let json = serde_json::to_string(&prefs).unwrap();
    let mut restored: Prefs = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.lyric_delay("12:102"), -200);
    assert_eq!(restored.lyric_delay("30"), 600);
    restored.set_lyric_delay("12", 0);
    assert_eq!(restored.lyric_delay("12:100"), 0);
    assert_eq!(restored.lyric_delay("30"), 600);
}

#[test]
fn room_dock_can_be_dragged_and_hidden() {
    let ctx = Context::default();
    style(&ctx);
    let (tx, rx) = mpsc::channel();
    let logo = ctx.load_texture("dock", ColorImage::new([1, 1], ink()), Default::default());
    let mut app = App::from_prefs(ctx.clone(), Prefs::default(), logo, tx, rx);
    let room = crate::together::RoomInfo {
        connected: true,
        is_host: true,
        host: 1,
        self_id: 1,
        address: String::new(),
        invite: None,
        peers: vec![],
        ping: None,
        lan_port: None,
    };
    let mut draw = |events| {
        let mut result = None;
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 650.))),
                events,
                ..Default::default()
            },
            |ctx| result = Some(app.paint_room_dock(ctx, &room)),
        );
        result.unwrap()
    };
    let _ = draw(vec![]);
    let (start, _, _) = draw(vec![]);
    let grip = start.min + vec2(12., 16.);
    let target = grip + vec2(100., -86.);
    let pointer = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let _ = draw(vec![Event::PointerMoved(grip)]);
    let _ = draw(vec![pointer(grip, true)]);
    let _ = draw(vec![Event::PointerMoved(target)]);
    let _ = draw(vec![pointer(target, false)]);
    let (moved, _, _) = draw(vec![]);
    assert!(moved.left() > start.left() + 50.);
    assert!(moved.top() < start.top() - 40.);
    let close = moved.right_top() + vec2(-19., 19.);
    let _ = draw(vec![Event::PointerMoved(close)]);
    let _ = draw(vec![pointer(close, true)]);
    assert!(draw(vec![pointer(close, false)]).1);
}

#[test]
fn search_field_leaves_room_for_the_adjacent_button() {
    let ctx = Context::default();
    style(&ctx);
    let mut query = String::new();
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(550., 320.))),
            ..Default::default()
        },
        |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.;
                    let start = ui.next_widget_position().x;
                    field(ui, &mut query, "\u{e001} Найти в плейлисте", 244., false);
                    let (button, _) = ui.allocate_exact_size(vec2(92., 32.), Sense::click());
                    assert!(button.left() >= start + 244. + 7.5);
                });
            });
        },
    );
}

#[test]
fn appearance_cards_render_and_apply_the_selected_palette() {
    let ctx = Context::default();
    style(&ctx);
    apply_theme(&ctx, "midnight", ThemePalette::default());
    assert_eq!(background(), Color32::from_rgb(9, 13, 22));
    assert_eq!(ctx.style().visuals.panel_fill, background());
    let mut prefs = Prefs::default();
    let frame = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(980., 800.))),
            ..Default::default()
        },
        |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                assert!(!appearance::appearance_cards(
                    ui,
                    &mut prefs,
                    Color32::LIGHT_RED
                ));
            });
        },
    );
    let text: Vec<_> = frame
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(shape) => Some(shape.galley.text()),
            _ => None,
        })
        .collect();
    for title in [
        "Шрифт приложения",
        "Minecraft",
        "Антиква",
        "Свой шрифт",
        "OLED",
        "Nord",
        "Своя",
    ] {
        assert!(text.contains(&title), "missing {title}");
    }
    style(&ctx);
}

#[tokio::test]
async fn artist_play_uses_the_full_cached_queue() {
    let ctx = Context::default();
    let (tx, rx) = mpsc::channel();
    let logo = ctx.load_texture("artist", ColorImage::new([1, 1], ink()), Default::default());
    let mut app = App::from_prefs(ctx, Prefs::default(), logo, tx, rx);
    app.page = Page::Artist("12".into());
    app.content.tracks = vec![TrackDto::default(); 5];
    let full: Vec<_> = (0..12)
        .map(|id| TrackDto {
            id: format!("local:missing-artist-test-{id}"),
            ..Default::default()
        })
        .collect();
    app.remember_artist_tracks("12".into(), full.clone());
    app.play_artist("12", false);
    assert!(app.player.queue == full);
    assert_eq!(app.player.index, 0);
}
