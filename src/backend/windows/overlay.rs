use super::{notify_icon::HiddenWindow, session::watched_process_id};
use gtk::glib::translate::ToGlibPtr;
use gtk::{glib, prelude::*};
use std::cell::Cell;
use std::time::Instant;
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey, UnregisterHotKey,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, HWND_TOPMOST,
    SWP_NOACTIVATE, SWP_NOSIZE, SetWindowPos, WM_HOTKEY,
};

unsafe extern "C" {
    fn gdk_win32_surface_get_handle(surface: *mut gtk::gdk::ffi::GdkSurface) -> HWND;
}

const SHORTCUT_ID: i32 = 1;
pub struct Shortcut(HiddenWindow);

impl Shortcut {
    pub fn register() -> std::io::Result<Self> {
        let window = HiddenWindow::for_class("ProBloxOverlayShortcut", Some(on_hotkey))?;
        if unsafe {
            RegisterHotKey(
                window.handle(),
                SHORTCUT_ID,
                MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                u32::from(b'O'),
            )
        } == 0
        {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Self(window))
    }
}
impl Drop for Shortcut {
    fn drop(&mut self) {
        unsafe { UnregisterHotKey(self.0.handle(), SHORTCUT_ID) };
    }
}
unsafe extern "system" fn on_hotkey(
    window: HWND,
    message: u32,
    key: WPARAM,
    data: LPARAM,
) -> LRESULT {
    if message == WM_HOTKEY && key == SHORTCUT_ID as usize {
        glib::idle_add_local_once(|| {
            if let Some(app) = gtk::gio::Application::default() {
                app.activate_action("game-overlay", None);
            }
        });
        return 0;
    }
    unsafe { DefWindowProcW(window, message, key, data) }
}

pub fn position(window: &gtk::Window, corner: u32) {
    let Some(surface) = window.surface() else {
        return;
    };
    unsafe {
        let handle = gdk_win32_surface_get_handle(surface.to_glib_none().0);
        let foreground = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(foreground, &mut pid);
        let anchor = if Some(pid) == watched_process_id() {
            foreground
        } else {
            handle
        };
        let monitor = MonitorFromWindow(anchor, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mut bounds = RECT::default();
        if GetMonitorInfoW(monitor, &mut info) == 0 || GetWindowRect(handle, &mut bounds) == 0 {
            return;
        }
        let work = info.rcWork;
        let margin = 20 * window.scale_factor();
        let x = if corner % 2 == 1 {
            work.left + margin
        } else {
            work.right - margin - (bounds.right - bounds.left)
        };
        let y = if corner >= 2 {
            work.bottom - margin - (bounds.bottom - bounds.top)
        } else {
            work.top + margin
        };
        SetWindowPos(
            handle,
            HWND_TOPMOST,
            x.max(work.left),
            y.max(work.top),
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[derive(Default)]
pub struct Meter {
    last: Cell<Option<(u32, Instant, u64)>>,
}

pub struct Sample {
    pub cpu: Option<f64>,
    pub memory_mib: Option<usize>,
}

fn ticks(value: FILETIME) -> u64 {
    (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
}

impl Meter {
    pub fn sample(&self) -> Option<Sample> {
        self.sample_process(watched_process_id()?)
    }

    pub fn reset(&self) {
        self.last.set(None);
    }

    fn sample_process(&self, id: u32) -> Option<Sample> {
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id) };
        if handle.is_null() {
            return None;
        }
        let [mut start, mut end, mut kernel, mut user] = [FILETIME::default(); 4];
        let mut memory = PROCESS_MEMORY_COUNTERS::default();
        let (known, resident) = unsafe {
            let known = GetProcessTimes(handle, &mut start, &mut end, &mut kernel, &mut user) != 0;
            let resident = K32GetProcessMemoryInfo(
                handle,
                &mut memory,
                size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ) != 0;
            CloseHandle(handle);
            (known, resident)
        };
        let now = Instant::now();
        let total = ticks(kernel) + ticks(user);
        let cpu = if known {
            self.last
                .replace(Some((id, now, total)))
                .and_then(|(last_id, time, previous)| {
                    if id != last_id || now == time {
                        return None;
                    }
                    let cores = std::thread::available_parallelism().ok()?.get() as f64;
                    Some(
                        (total.saturating_sub(previous) as f64
                            / 100_000.
                            / (now - time).as_secs_f64()
                            / cores)
                            .min(100.),
                    )
                })
        } else {
            None
        };
        Some(Sample {
            cpu,
            memory_mib: resident.then_some(memory.WorkingSetSize / (1024 * 1024)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_usage_needs_two_observations() {
        let meter = Meter::default();
        let id = std::process::id();
        let first = meter.sample_process(id).unwrap();
        assert!(first.memory_mib.is_some());
        assert_eq!(first.cpu, None);
        std::thread::sleep(std::time::Duration::from_millis(10));
        let second = meter.sample_process(id).unwrap();
        assert!((0.0..=100.0).contains(&second.cpu.unwrap()));
        meter.reset();
        assert_eq!(meter.sample_process(id).unwrap().cpu, None);
    }
}
