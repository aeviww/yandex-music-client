use crate::{music::artist, App};
use eframe::egui::{Context, ViewportCommand};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
#[cfg(windows)]
#[path = "tray/windows.rs"]
mod windows;

#[derive(Default)]
pub(crate) struct Tray {
    initialized: bool,
    #[cfg(not(target_os = "linux"))]
    icon: Option<TrayIcon>,
    #[cfg(not(target_os = "linux"))]
    tooltip: Option<(u64, bool)>,
    #[cfg(target_os = "linux")]
    active: std::sync::Arc<std::sync::atomic::AtomicBool>,
    #[cfg(target_os = "linux")]
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub quitting: bool,
    #[cfg(windows)]
    windows: windows::WindowWake,
    #[cfg(windows)]
    hidden: bool,
}

fn menu() -> Result<Menu, Box<dyn std::error::Error>> {
    let menu = Menu::new();
    menu.append(&MenuItem::with_id("show", "Открыть mashiro", true, None))?;
    menu.append(&PredefinedMenuItem::separator())?;
    for (id, name) in [
        ("toggle", "Пауза / Продолжить"),
        ("prev", "Предыдущий трек"),
        ("next", "Следующий трек"),
        ("like", "Нравится"),
    ] {
        menu.append(&MenuItem::with_id(id, name, true, None))?;
    }
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&MenuItem::with_id("quit", "Выйти", true, None))?;
    Ok(menu)
}

fn build() -> Result<TrayIcon, Box<dyn std::error::Error>> {
    let image = image::load_from_memory(include_bytes!("../icon.png"))?
        .resize(64, 64, image::imageops::FilterType::Lanczos3)
        .into_rgba8();
    let (width, height) = image.dimensions();
    let icon = Icon::from_rgba(image.into_raw(), width, height)?;
    Ok(TrayIconBuilder::new()
        .with_id("mashiro-tray")
        .with_icon(icon)
        .with_tooltip("mashiro")
        .with_menu_on_left_click(false)
        .with_menu(Box::new(menu()?))
        .build()?)
}

impl Tray {
    #[cfg(windows)]
    pub(crate) fn bind_window(&mut self, frame: &eframe::Frame) {
        self.windows.bind(frame);
    }

    #[cfg(windows)]
    pub(crate) fn monitor_work_area(&self) -> Option<[i32; 4]> {
        self.windows.monitor_work_area()
    }

    pub fn available(&self) -> bool {
        #[cfg(not(target_os = "linux"))]
        {
            self.icon.is_some()
        }
        #[cfg(target_os = "linux")]
        {
            self.active.load(std::sync::atomic::Ordering::Acquire)
        }
    }

    fn init(&mut self, ctx: &Context, apply: std::sync::mpsc::Sender<crate::Update>) {
        self.initialized = true;
        let repaint = ctx.clone();
        let events = apply.clone();
        #[cfg(windows)]
        let window = self.windows.handle;
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let _ = events.send(Box::new(move |app| app.tray_action(event.id().as_ref())));
            repaint.request_repaint();
            #[cfg(windows)]
            windows::wake(window);
        }));
        let repaint = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            let reveal = match event {
                TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                } => true,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } => cfg!(target_os = "macos"),
                _ => false,
            };
            if reveal {
                let _ = apply.send(Box::new(|app| app.tray_action("show")));
                repaint.request_repaint();
                #[cfg(windows)]
                windows::wake(window);
            }
        }));
        #[cfg(not(target_os = "linux"))]
        match build() {
            Ok(icon) => self.icon = Some(icon),
            Err(error) => eprintln!("Не удалось открыть системный трей: {error}"),
        }
        #[cfg(target_os = "linux")]
        {
            use std::{sync::atomic::Ordering, time::Duration};
            let active = self.active.clone();
            let stop = self.stop.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                    gtk::init()?;
                    let _icon = build()?;
                    let event_loop = gtk::glib::MainLoop::new(None, false);
                    let quit = event_loop.clone();
                    gtk::glib::timeout_add_local(Duration::from_millis(100), move || {
                        if stop.load(Ordering::Acquire) {
                            quit.quit();
                            return gtk::glib::ControlFlow::Break;
                        }
                        gtk::glib::ControlFlow::Continue
                    });
                    active.store(true, Ordering::Release);
                    ctx.request_repaint();
                    event_loop.run();
                    active.store(false, Ordering::Release);
                    Ok(())
                })();
                if let Err(error) = result {
                    eprintln!("Не удалось открыть системный трей: {error}");
                }
            });
        }
    }
}

#[cfg(target_os = "linux")]
impl Drop for Tray {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Release);
    }
}

impl App {
    pub(crate) fn update_tray(&mut self, ctx: &Context) {
        if self.native_window && !self.tray.initialized {
            self.tray.init(ctx, self.tx.clone());
        }
        let _hidden = hide_on_close(
            ctx,
            self.prefs.close_to_tray && self.tray.available() && !self.tray.quitting,
        );
        #[cfg(windows)]
        {
            self.tray.hidden |= _hidden;
            let pulse = self.tray.hidden
                && (self.player.loading || self.playing() || self.together.active());
            self.tray.windows.keep_running(pulse);
        }
        #[cfg(not(target_os = "linux"))]
        {
            let tooltip = (self.player.serial, self.playing());
            if self.tray.tooltip != Some(tooltip) {
                self.tray.tooltip = Some(tooltip);
                let text = self.current().map_or_else(
                    || "mashiro".into(),
                    |track| format!("{} · {}", track.title, artist(track)),
                );
                // Windows limits the notification tooltip to 127 UTF-16 code units.
                let mut units = 0;
                let text: String = text
                    .chars()
                    .take_while(|c| {
                        units += c.len_utf16();
                        units <= 127
                    })
                    .collect();
                if let Some(icon) = &self.tray.icon {
                    let _ = icon.set_tooltip(Some(text));
                }
            }
        }
    }

    fn tray_action(&mut self, action: &str) {
        match action {
            "show" => {
                #[cfg(windows)]
                {
                    self.tray.hidden = false;
                }
                self.ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                self.ctx
                    .send_viewport_cmd(ViewportCommand::Minimized(false));
                self.ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            "quit" => {
                self.tray.quitting = true;
                self.ctx.send_viewport_cmd(ViewportCommand::Close);
                #[cfg(windows)]
                self.tray.windows.close();
            }
            "toggle" => self.toggle(),
            "prev" => self.play(self.player.index.saturating_sub(1)),
            "next" => self.next(false),
            "like" => self.rate_current(false),
            _ => {}
        }
    }
}

fn hide_on_close(ctx: &Context, enabled: bool) -> bool {
    if enabled && ctx.input(|input| input.viewport().close_requested()) {
        ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{RawInput, ViewportEvent, ViewportId};

    #[test]
    fn close_is_cancelled_only_when_hiding_to_tray() {
        for enabled in [false, true] {
            let ctx = Context::default();
            let mut input = RawInput::default();
            input
                .viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .events
                .push(ViewportEvent::Close);
            let frame = ctx.run(input, |ctx| {
                hide_on_close(ctx, enabled);
            });
            let commands = &frame.viewport_output[&ViewportId::ROOT].commands;
            assert_eq!(
                commands
                    .iter()
                    .any(|cmd| matches!(cmd, ViewportCommand::CancelClose)),
                enabled
            );
            assert_eq!(
                commands
                    .iter()
                    .any(|cmd| matches!(cmd, ViewportCommand::Visible(false))),
                enabled
            );
        }
    }
}

#[cfg(all(test, windows))]
#[path = "tray/windows_tests.rs"]
mod windows_tests;
