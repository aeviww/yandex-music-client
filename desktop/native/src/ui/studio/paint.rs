use super::{layout::*, *};
impl Panel {
    pub fn face(&self, a: &Item) -> FontId {
        let size = if a.size == 0 { self.size } else { a.size } as f32;
        let n = if a.font == 0 { self.font } else { a.font };
        APP_FONTS.get(n.wrapping_sub(1) as usize).map_or_else(
            || font(size, false),
            |(_, _, k)| FontId::new(size, FontFamily::Name((*k).into())),
        )
    }
    pub fn ink(&self) -> Color32 {
        self.text.map(rgb).unwrap_or_else(ink_dim)
    }
}
impl Motion {
    pub fn transition(&self, ctx: &Context, id: Id, active: bool, enabled: bool) -> f32 {
        let target = if active { 1. } else { 0. };
        let t = ctx.animate_value_with_time(
            id,
            target,
            if enabled && self.effect != Effect::None {
                self.ms as f32 / 1000.
            } else {
                0.
            },
        );
        match self.effect {
            Effect::Bounce => t + 0.12 * (t * std::f32::consts::TAU).sin(),
            Effect::Lift => t * t,
            Effect::Fade => t * t * (3. - 2. * t),
            _ => t,
        }
    }
    pub fn pulse(&self, ctx: &Context, id: Id, trigger: bool, enabled: bool) -> f32 {
        if !enabled || self.ms == 0 || self.effect == Effect::None {
            return 0.;
        }
        let now = ctx.input(|i| i.time);
        let start = ctx
            .data_mut(|d| {
                if trigger {
                    d.insert_temp(id, now);
                }
                d.get_temp::<f64>(id)
            })
            .unwrap_or(-10.);
        let t = ((now - start) * 1000. / self.ms as f64).clamp(0., 1.) as f32;
        if t >= 1. {
            return 0.;
        }
        ctx.request_repaint();
        (t * std::f32::consts::PI).sin()
    }
    pub fn apply(&self, ui: &mut Ui, r: Rect, t: f32) -> Rect {
        let v = self.distance as f32 * t;
        match self.effect {
            Effect::Slide => r.translate(vec2(v, 0.)),
            Effect::Lift => r.translate(vec2(0., -v)),
            Effect::Bounce => r.translate(vec2(0., -v * (t * 4.).sin())),
            Effect::Fade => {
                ui.multiply_opacity(1. - 0.65 * t);
                r
            }
            Effect::Custom if !self.frames.is_empty() => {
                let step = t.clamp(0., 1.) * self.frames.len() as f32;
                let i = step as usize;
                let before = if i == 0 {
                    [0, 0, 100]
                } else {
                    self.frames[i - 1]
                };
                let after = self.frames.get(i).copied().unwrap_or(before);
                let [x, y, a] =
                    [0, 1, 2].map(|n| egui::lerp(before[n] as f32..=after[n] as f32, step.fract()));
                ui.multiply_opacity(a / 100.);
                r.translate(vec2(x, y))
            }
            Effect::None | Effect::Custom => r,
        }
    }
    pub fn hover(&self, ui: &mut Ui, r: Rect, on: bool) -> Rect {
        if !on || self.effect == Effect::None {
            return r;
        }
        let t = self.transition(
            ui.ctx(),
            ui.id().with("hover"),
            ui.rect_contains_pointer(r),
            on,
        );
        self.apply(ui, r, t)
    }
}
impl Studio {
    pub(crate) fn design<'a>(&'a self, p: &'a Prefs) -> Option<&'a Design> {
        if p.theme == "custom" {
            Some(&p.local_style.design)
        } else {
            self.preset.as_ref()
        }
    }
    pub(in crate::ui) fn asset(
        &mut self,
        ctx: &Context,
        p: &Prefs,
        key: &str,
    ) -> Option<TextureId> {
        if p.theme != "custom" {
            return None;
        }
        match key {
            "logo" => &mut self.clips.logo,
            "search" => &mut self.clips.search,
            "volume" => &mut self.clips.volume,
            "progress" => &mut self.clips.marker,
            _ => return None,
        }
        .as_mut()
        .map(|c| c.texture(ctx, p.motion))
    }
    pub(in crate::ui) fn backdrop(
        &mut self,
        ui: &Ui,
        p: &Prefs,
        panel: &Panel,
        color: Option<[u8; 3]>,
    ) -> Rect {
        let r = ui.max_rect().shrink(panel.inset as f32);
        if p.theme == "custom" && panel.opacity < 100 {
            if let Some(c) = &mut self.clips.background {
                c.glass(ui, r, panel.blur, panel.radius, p.motion);
            }
        }
        let fill = color.map(rgb).unwrap_or_else(|| {
            if panel.inset > 0 {
                surface()
            } else {
                background()
            }
        });
        ui.painter().rect_filled(
            r,
            panel.radius,
            fill.gamma_multiply(panel.opacity as f32 / 100.),
        );
        r
    }
}
