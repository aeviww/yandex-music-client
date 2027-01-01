//! Application construction and background-task dispatch.
use super::*;
mod account;

impl App {
    pub(crate) fn new(ctx: Context) -> Self {
        ui::style(&ctx);
        let (tx, rx) = mpsc::channel();
        let mut prefs = preferences::load();
        let choices = choices::Choices::load();
        choices.restore(&mut prefs);
        prefs.restore_classic_defaults();
        prefs.migrate_themes();
        prefs.upgrade_catalog_layouts();
        let logo = ctx.load_texture(
            "logo",
            pixels(image::load_from_memory(include_bytes!("../icon.png")).unwrap()),
            Default::default(),
        );
        let mut a = Self::from_prefs(ctx, prefs, logo, tx, rx);
        a.native_window = true;
        a.choices = choices.into();
        if let Some(id) = theme_link::argument() { a.request_theme(id); }
        web_login::listen(a.ctx.clone(), a.tx.clone());
        if !std::env::args().any(|s| s == "--offline") {
            if let Ok(t) = key().and_then(|k| k.get_password().map_err(|e| e.to_string())) {
                a.authenticate(t, false)
            }
        } else {
            a.offline()
        }
        a.web_login = web_login::link::argument();
        a.social.open_later = social::argument();
        a
    }
    pub(crate) fn from_prefs(
        ctx: Context,
        prefs: Prefs,
        logo: TextureHandle,
        tx: mpsc::Sender<Update>,
        rx: mpsc::Receiver<Update>,
    ) -> Self {
        Self {
            updates: Default::default(),
            ducking: Default::default(),
            studio: Default::default(),
            theme_catalog: Default::default(),
            web_login: None,
            tray: Default::default(),
            discord: Default::default(),
            analytics: Default::default(),
            together: Default::default(),
            invites: Default::default(),
            native_window: false,
            ctx,
            tx,
            rx,
            api: Arc::new(Yandex::new("")),
            uid: 0,
            name: String::new(),
            avatar: None,
            login: true,
            manual: false,
            token: String::new(),
            code: String::new(),
            busy: false,
            view: View {
                station: "user:onyourwave".into(),
                stations: vec![("user:onyourwave".into(), "Моя волна".into())],
                ..Default::default()
            },
            meter: Arc::default(),
            wave_fx: Default::default(),
            palettes: HashMap::new(),
            auth_rev: 0,
            auto_wave: false,
            new_list: String::new(),
            page: Page::Home,
            back: vec![],
            rev: 0,
            content: Content::default(),
            loading: false,
            error: String::new(),
            query: String::new(),
            filter: String::new(),
            tab: 0,
            playlists: vec![],
            liked: HashSet::new(),
            disliked: HashSet::new(),
            rating_rev: 0,
            local: vec![],
            player: Player::default(),
            prefs,
            choices: Default::default(),
            social: Default::default(),
            images: HashMap::new(),
            limit: Arc::new(tokio::sync::Semaphore::new(5)),
            logo,
        }
    }
    pub(crate) fn task<T: Send + 'static>(
        &self,
        f: impl std::future::Future<Output = Result<T, String>> + Send + 'static,
        apply: impl FnOnce(&mut App, Result<T, String>) + Send + 'static,
    ) {
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        tokio::spawn(async move {
            let result = f.await;
            let _ = tx.send(Box::new(move |a| apply(a, result)));
            ctx.request_repaint();
        });
    }
}
