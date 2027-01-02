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
    show_for_site(
        app,
        ctx,
        id,
        host(crate::web_login::site_origin()),
        action,
        body,
    )
}

fn host(origin: &str) -> &str {
    origin.split_once("://").map_or(origin, |(_, host)| host)
}

pub(crate) fn show_for_site(
    app: &App,
    ctx: &Context,
    id: &str,
    site: &str,
    action: Option<&str>,
    body: impl FnOnce(&mut Ui),
) -> Choice {
    let mut choice = Choice::Wait;
    let modal = Modal::new(Id::new(id)).frame(dialog()).show(ctx, |ui| {
        ui.set_width((ctx.screen_rect().width() - 84.).clamp(270., 404.));
        ui.spacing_mut().item_spacing = vec2(8., 0.);
        ui.horizontal(|ui| {
            ui.add(Image::new((app.logo.id(), Vec2::splat(20.))));
            label(ui, site, 13., false, ink_dim());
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
                ui.spacing_mut().item_spacing.x = 8.;
                if primary(ui, action) {
                    choice = Choice::Accept;
                }
                if secondary(ui, "Отмена") {
                    choice = Choice::Dismiss;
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

pub(crate) fn login(
    app: &App,
    ctx: &Context,
    origin: &str,
    code: &str,
    left: u64,
    target: Option<(&str, &str)>,
) -> Choice {
    let site = host(origin);
    let link = target.is_some();
    show_for_site(
        app,
        ctx,
        "web-login",
        site,
        Some(if link { "Связать" } else { "Подтвердить вход" }),
        |ui| {
            label(ui, if link { "Связать приложение и сайт?" } else { "Войти на сайт?" }, 20., true, ink());
            ui.add_space(8.);
            let handle = target.map(|(_, handle)| handle).or_else(|| app.site_person().map(|person| person.handle.as_str()));
            ui.horizontal(|ui| {
                label(ui, USER, 16., false, ink_dim());
                label(
                    ui,
                    handle.map_or_else(
                        || "Привязанный профиль mashiro".to_owned(),
                        |handle| format!("Профиль на сайте · @{handle}"),
                    ),
                    13.5,
                    false,
                    ink_dim(),
                );
            });
            if let Some((name, _)) = target {
                ui.add_space(4.);
                paragraph(ui, name, 13.5);
            }
            ui.add_space(20.);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 76.), Sense::hover());
            let a = app.accent();
            let paint = ui.painter();
            paint.rect_filled(r, studio::corners().cards, blend(background(), a, 0.095));
            paint.rect_stroke(
                r,
                studio::corners().cards,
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
                    preview_font("jetbrains", 28.),
                    blend(a, ink(), 0.55),
                );
            }
            ui.add_space(14.);
            paragraph(ui, if link {
                "Сверьте код и имя профиля с открытой страницей сайта. Подтверждайте только свою привязку."
            } else {
                "Сверьте код с браузером. Если вы не запрашивали вход или код отличается, нажмите «Отмена»."
            }, 14.);
            ui.add_space(10.);
            paragraph(ui, if link {
                "Сайт выдаст ключи mashiro для этого компьютера. Токен Яндекс Музыки останется в приложении."
            } else {
                "Для входа используется отдельный ключ mashiro. Токен Яндекс Музыки не отправляется."
            }, 12.5);
            if link && app.bound_site_token().is_some() {
                ui.add_space(6.);
                paragraph(ui, "Новая привязка заменит текущую. Разрешения на отправку активности нужно будет выбрать заново.", 12.5);
            }
            ui.add_space(6.);
            paragraph(ui, &format!("Код действует ещё {left} с."), 12.5);
        },
    )
}

pub(crate) fn message(
    app: &App,
    ctx: &Context,
    origin: &str,
    title: &str,
    text: &str,
    action: Option<&str>,
) -> Choice {
    let mut done = false;
    let choice = show_for_site(app, ctx, "web-login", host(origin), action, |ui| {
        label(ui, title, 20., true, ink());
        ui.add_space(8.);
        paragraph(ui, text, 14.);
        if action.is_none() {
            ui.add_space(20.);
            done = primary(ui, "Готово");
        }
    });
    if done {
        Choice::Dismiss
    } else {
        choice
    }
}

pub(crate) fn waiting(app: &App, ctx: &Context, origin: &str, text: &str) -> Choice {
    show_for_site(app, ctx, "web-login", host(origin), None, |ui| {
        ui.horizontal(|ui| {
            ui.spinner();
            label(ui, text, 16., true, ink());
        });
    })
}
