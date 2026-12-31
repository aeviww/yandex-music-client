use super::*;
const PREVIEW: &str = "studio-live-preview";
pub(super) fn open(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp(Id::new(PREVIEW), true));
}
impl App {
    pub(in crate::ui) fn preview_theme(&mut self, ctx: &Context) -> bool {
        let id = Id::new(PREVIEW);
        if !ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
            return false;
        }
        if self.page != Page::Settings
            || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            ctx.data_mut(|d| d.remove::<bool>(id));
            return false;
        }
        self.player_bar(ctx);
        self.sidebar(ctx);
        self.header(ctx);
        CentralPanel::default().frame(panel()).show(ctx, |ui| {
            self.studio.wallpaper(ui, &self.prefs);
            ScrollArea::vertical().show(ui, |ui| {
                let width = (ui.available_width() - 48.).clamp(170., 960.);
                let padding = ((ui.available_width() - width) / 2.).max(0.);
                egui::Frame::new()
                    .inner_margin(Margin::symmetric(padding.min(120.) as i8, 24))
                    .show(ui, |ui| {
                        let x = ui.max_rect().center().x;
                        let rect = Rect::from_min_size(
                            pos2(x - width / 2., ui.cursor().top()),
                            vec2(width, 0.),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                            ui.horizontal_wrapped(|ui| {
                                label(ui, self.prefs.theme_title(), 28., true, ink());
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if primary(ui, "Вернуться к настройкам") {
                                        ctx.data_mut(|d| d.remove::<bool>(id));
                                    }
                                });
                            });
                            ui.add_space(18.);
                            self.home_wave(
                                ui,
                                (ctx.available_rect().height() - 466.).clamp(104., 210.),
                                None,
                            );
                            ui.add_space(24.);
                            heading(ui, "Темы");
                            let light = self.prefs.palette().is_light();
                            let mut cards = super::look::builtin_cards(light);
                            cards.extend(super::look::builtin_cards(!light));
                            if let Some(key) =
                                super::look::theme_grid(ui, &cards, &self.prefs.theme, false)
                            {
                                self.prefs.select_theme(key);
                                self.save_prefs();
                                ctx.request_repaint();
                            }
                        });
                    });
            });
        });
        true
    }
}
