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
        "logo",
        pixels(image::load_from_memory(include_bytes!("../../icon.png")).unwrap()),
        Default::default(),
    );
    let mut app = App::from_prefs(ctx.clone(), Prefs::default(), logo, tx, rx);
    app.content.neuro = (0..5)
        .map(|i| NeuroItemDto {
            id: i.to_string(),
            title: "Нейромузыка".into(),
            cover_url: None,
            color: Some("#445566".into()),
            text_color: Some("#ffffff".into()),
        })
        .collect();
    app.playlists = (0..5)
        .map(|i| PlaylistDto {
            kind: i,
            title: "Плейлист".into(),
            track_count: 12,
            cover_url: None,
            owner_uid: Some(1),
        })
        .collect();
    for width in [240., 360., 900.] {
        let result = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 420.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    app.playlist_cards(ui);
                    app.neuro_cards(ui);
                });
            },
        );
        assert!(!result.shapes.is_empty());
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
            Some(Page::Collection),
            Some(Page::Queue),
            Some(Page::Pinned),
            Some(Page::Artist("1".into())),
            Some(Page::Track("1".into())),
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
