use super::*;
use eframe::egui::{ColorImage, ViewportBuilder};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};
use tray_icon::menu::ContextMenu;
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{
        GetMenuItemCount, GetMenuItemID, IsWindow, IsWindowVisible, PostMessageW, HMENU, WM_CLOSE,
        WM_COMMAND, WM_LBUTTONDBLCLK,
    },
};
use winit::platform::windows::EventLoopBuilderExtWindows;

// Notification message registered by the tray-icon Windows adapter.
const TRAY_NOTIFICATION: u32 = 6002;

struct TestWindow {
    app: App,
    report: Option<mpsc::Sender<Result<(), &'static str>>>,
    exited: Arc<AtomicBool>,
}

impl eframe::App for TestWindow {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        eframe::App::update(&mut self.app, ctx, frame);
        let Some(report) = self.report.take() else {
            return;
        };
        eprintln!("Windows app frame rendered");
        let Some(icon) = &self.app.tray.icon else {
            let _ = report.send(Err("Не удалось создать значок Windows"));
            self.app.tray.quitting = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        };
        let binding = frame.window_handle().unwrap();
        let RawWindowHandle::Win32(window) = binding.as_raw() else {
            panic!("Expected Win32 window")
        };
        let window = window.hwnd.get();
        let icon_window = icon.window_handle() as isize;
        let menu = menu().unwrap();
        let handle = menu.hpopupmenu() as HMENU;
        let (open, quit) = unsafe {
            (
                GetMenuItemID(handle, 0),
                GetMenuItemID(handle, GetMenuItemCount(handle) - 1),
            )
        };
        eprintln!("Tray commands: open={open}, quit={quit}");
        icon.set_menu(Some(Box::new(menu)));
        let exited = self.exited.clone();
        std::thread::spawn(move || {
            let window = window as HWND;
            let icon = icon_window as HWND;
            let result = verify_window(window, icon, open, quit, &exited);
            if let Err(error) = result {
                eprintln!("{error}");
                std::process::exit(1);
            }
            let _ = report.send(result);
        });
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        eprintln!(
            "App event loop reached exit; tray quit = {}",
            self.app.tray.quitting
        );
        self.exited.store(self.app.tray.quitting, Ordering::Release);
    }
}

fn verify_window(
    window: HWND,
    icon: HWND,
    open: u32,
    quit: u32,
    exited: &AtomicBool,
) -> Result<(), &'static str> {
    let wait = |condition: &dyn Fn() -> bool, error| {
        let started = Instant::now();
        while !condition() {
            if started.elapsed() > Duration::from_secs(5) {
                return Err(error);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        Ok(())
    };
    let visible = || unsafe { IsWindowVisible(window) != 0 };
    let hidden = || unsafe { IsWindow(window) != 0 && IsWindowVisible(window) == 0 };
    let post = |target, message, wparam, lparam| {
        if unsafe { PostMessageW(target, message, wparam, lparam) } == 0 {
            Err("Windows не приняла событие окна")
        } else {
            Ok(())
        }
    };
    wait(&visible, "Начальное окно не открылось")?;
    eprintln!("Initial window visible");
    post(window, WM_CLOSE, 0, 0)?;
    wait(&hidden, "Закрытие окна не свернуло его в трей")?;
    eprintln!("Window hidden; selecting Open from tray");
    post(icon, WM_COMMAND, open as usize, 0)?;
    wait(&visible, "Пункт меню трея не вернул окно")?;
    eprintln!("Restored by tray menu");
    post(window, WM_CLOSE, 0, 0)?;
    wait(&hidden, "Повторное закрытие не скрыло окно")?;
    post(icon, TRAY_NOTIFICATION, 0, WM_LBUTTONDBLCLK as isize)?;
    wait(&visible, "Двойное нажатие по значку не вернуло окно")?;
    eprintln!("Restored by tray double-click");
    post(window, WM_CLOSE, 0, 0)?;
    wait(&hidden, "Окно перед выходом не скрылось")?;
    post(icon, WM_COMMAND, quit as usize, 0)?;
    wait(
        &|| exited.load(Ordering::Acquire),
        "Выход из трея не завершил работу окна",
    )
}

#[test]
#[ignore = "opens a temporary Windows window and exercises the real notification icon"]
fn live_windows_tray_close_restore_quit() {
    let (report, outcome) = mpsc::channel();
    eframe::run_native(
        "Mashiro noweb · проверка трея",
        eframe::NativeOptions {
            viewport: ViewportBuilder::default().with_inner_size([650., 520.]),
            event_loop_builder: Some(Box::new(|builder| {
                builder.with_any_thread(true);
            })),
            ..Default::default()
        },
        Box::new(move |cc| {
            crate::ui::style(&cc.egui_ctx);
            let logo =
                cc.egui_ctx
                    .load_texture("fixture", ColorImage::default(), Default::default());
            let (tx, rx) = mpsc::channel();
            let mut app = App::from_prefs(cc.egui_ctx.clone(), Default::default(), logo, tx, rx);
            app.native_window = true;
            Ok(Box::new(TestWindow {
                app,
                report: Some(report),
                exited: Arc::default(),
            }))
        }),
    )
    .expect("Windows event loop failed");
    outcome
        .recv_timeout(Duration::from_secs(8))
        .expect("No Windows tray report")
        .unwrap();
}
