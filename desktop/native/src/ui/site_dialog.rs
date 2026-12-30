use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Choice {
    Wait,
    Dismiss,
    Accept,
}

pub(crate) fn paragraph(ui: &mut Ui, message: &str, size: f32) {
    ui.add(
        Label::new(
            RichText::new(message)
                .font(font(size, false))
                .color(ink_dim()),
        )
        .wrap(),
    );
}

pub(crate) fn show(
    app: &App,
    ctx: &Context,
    id: &str,
    action: Option<&str>,
    body: impl FnOnce(&mut Ui),
) -> Choice {
    show_for_site(app, ctx, id, "themashiro.cv", action, body)
}

fn show_for_site(
    app: &App,
    ctx: &Context,
    id: &str,
    site: &str,
    action: Option<&str>,
    body: impl FnOnce(&mut Ui),
) -> Choice {
    let a = app.accent();
    let mut choice = Choice::Wait;
    let modal = Modal::new(Id::new(id))
        .backdrop_color(Color32::from_black_alpha(167))
        .frame(
            egui::Frame::new()
                .fill(surface())
                .corner_radius(22)
                .stroke(Stroke::new(1_f32, divider()))
                .inner_margin(24),
        )
        .show(ctx, |ui| {
            ui.set_width((ctx.screen_rect().width() - 84.).clamp(270., 404.));
            ui.spacing_mut().item_spacing = vec2(8., 0.);
            ui.horizontal(|ui| {
                ui.add(Image::new((app.logo.id(), Vec2::splat(22.))).tint(ink()));
                label(ui, site, 14., true, ink_dim());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon(ui, X, "Закрыть", ink_dim()) {
                        choice = Choice::Dismiss;
                    }
                });
            });
            ui.add_space(16.);
            body(ui);
            if let Some(action) = action {
                ui.add_space(22.);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.;
                    let w = ui.available_width();
                    let secondary = (w * 0.36).round();
                    if btn(ui, "Отмена", secondary, 44., raised(), ink(), 15.).clicked() {
                        choice = Choice::Dismiss;
                    }
                    if btn(ui, action, w - secondary - 10., 44., a, accent_text(a), 15.).clicked() {
                        choice = Choice::Accept;
                    }
                });
            }
        });
    if modal.should_close() {
        Choice::Dismiss
    } else {
        choice
    }
}

pub(crate) fn login(app: &App, ctx: &Context, origin: &str, code: &str) -> Choice {
    let site = origin.split_once("://").map_or(origin, |(_, site)| site);
    show_for_site(
        app,
        ctx,
        "web-login",
        site,
        Some("Подтвердить вход"),
        |ui| {
            label(ui, "Вход на сайт", 27., true, ink());
            ui.add_space(8.);
            ui.horizontal(|ui| {
                label(ui, USER, 16., false, ink_dim());
                label(
                    ui,
                    format!("Яндекс · {}", app.account_display_name()),
                    15.,
                    false,
                    ink_dim(),
                );
            });
            ui.add_space(20.);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 86.), Sense::hover());
            let a = app.accent();
            let paint = ui.painter();
            paint.rect_filled(r, 15., blend(background(), a, 0.095));
            paint.rect_stroke(
                r,
                15.,
                Stroke::new(1_f32, blend(surface(), a, 0.28)),
                StrokeKind::Inside,
            );
            let step = (r.width() / 7.5).min(46.);
            for (i, c) in code.chars().enumerate() {
                let center = r.center() + vec2((i as f32 - 2.5) * step, 0.);
                paint.text(
                    center,
                    Align2::CENTER_CENTER,
                    c,
                    FontId::monospace(35.),
                    blend(a, ink(), 0.55),
                );
            }
            ui.add_space(15.);
            paragraph(ui,"Сверь код с браузером. Если ты не запрашивал вход или код отличается, нажми «Отмена».",15.);
            ui.add_space(16.);
            line(ui);
            ui.add_space(13.);
            paragraph(ui, &format!("Для проверки аккаунта mashiro передаст токен Яндекса на {origin}. Сервер не сохраняет токен."), 13.);
        },
    )
}
