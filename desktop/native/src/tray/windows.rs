use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::time::Duration;
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE, WM_PAINT},
};

#[derive(Default)]
pub(super) struct WindowWake {
    pub handle: isize,
    pulse: Option<tokio::task::JoinHandle<()>>,
}

impl WindowWake {
    pub fn bind(&mut self, frame: &eframe::Frame) {
        if self.handle == 0 {
            if let Ok(handle) = frame.window_handle() {
                if let RawWindowHandle::Win32(window) = handle.as_raw() {
                    self.handle = window.hwnd.get();
                }
            }
        }
    }

    pub fn keep_running(&mut self, active: bool) {
        if active && self.handle != 0 && self.pulse.is_none() {
            let handle = self.handle;
            self.pulse = Some(tokio::spawn(async move {
                loop {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    if !wake(handle) {
                        break;
                    }
                }
            }));
        } else if !active {
            if let Some(task) = self.pulse.take() {
                task.abort();
            }
        }
    }

    pub fn close(&self) {
        if self.handle != 0 {
            unsafe {
                PostMessageW(self.handle as HWND, WM_CLOSE, 0, 0);
            }
            wake(self.handle);
        }
    }
}

impl Drop for WindowWake {
    fn drop(&mut self) {
        self.keep_running(false);
    }
}

pub(super) fn wake(handle: isize) -> bool {
    // Hidden windows may not receive the paint requested by winit.
    // Post it to Mashiro's own window to run pending app work.
    handle != 0 && unsafe { PostMessageW(handle as HWND, WM_PAINT, 0, 0) != 0 }
}
