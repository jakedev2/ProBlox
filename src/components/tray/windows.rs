use super::{TrayRequest, TrayStatus, properties_that_decide_tray_status};
use crate::backend::notify_icon::{HiddenWindow, ICON_CLICKED, NotifyIcon};
use crate::backend::text::null_terminated;
use crate::localization::tr;
use crate::state::AppState;
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::io;
use std::ptr::null;
use std::rc::Rc;
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DefWindowProcW, DestroyMenu, GetCursorPos, HMENU, MF_GRAYED,
    MF_POPUP, MF_SEPARATOR, MF_STRING, PostMessageW, RegisterWindowMessageW, SetForegroundWindow,
    TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_LBUTTONUP, WM_NULL,
    WM_RBUTTONUP,
};

thread_local! {
    static SHOWN_TRAY: RefCell<Option<Rc<Tray>>> = const { RefCell::new(None) };
}

struct Tray {
    icon: NotifyIcon,
    window: HiddenWindow,
    state: AppState,
    on_request: Box<dyn Fn(TrayRequest)>,
}

pub struct TrayIcon {
    state: AppState,
    watchers: Vec<glib::SignalHandlerId>,
}

impl TrayIcon {
    pub fn show(state: &AppState, on_request: impl Fn(TrayRequest) + 'static) -> io::Result<Self> {
        let window = HiddenWindow::handling_messages_with(Some(handle_message))?;
        let icon = NotifyIcon::add(&window, &tip(state))?;
        SHOWN_TRAY.set(Some(Rc::new(Tray {
            icon,
            window,
            state: state.clone(),
            on_request: Box::new(on_request),
        })));

        let watchers =
            state.connect_properties_notify(&properties_that_decide_tray_status(), |state| {
                if let Some(tray) = shown_tray()
                    && let Err(error) = tray.icon.change_tip(&tip(state))
                {
                    eprintln!("The tray icon kept its old text: {error}");
                }
            });
        Ok(Self {
            state: state.clone(),
            watchers,
        })
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        for watcher in self.watchers.drain(..) {
            self.state.disconnect(watcher);
        }
        SHOWN_TRAY.take();
    }
}

fn shown_tray() -> Option<Rc<Tray>> {
    SHOWN_TRAY.with_borrow(Clone::clone)
}

fn tip(state: &AppState) -> String {
    format!("ProBlox\n{}", TrayStatus::of(state).description)
}

unsafe extern "system" fn handle_message(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == ICON_CLICKED {
        match lparam as u32 {
            WM_LBUTTONUP => {
                glib::idle_add_local_once(|| {
                    if let Some(tray) = shown_tray() {
                        (tray.on_request)(TrayRequest::OpenHome);
                    }
                });
            }
            WM_RBUTTONUP => {
                glib::idle_add_local_once(|| {
                    if let Some(tray) = shown_tray()
                        && let Some(request) = tray.ask_with_menu()
                    {
                        (tray.on_request)(request);
                    }
                });
            }
            _ => {}
        }
        return 0;
    }
    if message == taskbar_was_restarted()
        && let Some(tray) = shown_tray()
    {
        let _ = tray.icon.show(&tip(&tray.state));
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

fn taskbar_was_restarted() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    *MESSAGE.get_or_init(|| {
        let name = null_terminated("TaskbarCreated");
        unsafe { RegisterWindowMessageW(name.as_ptr()) }
    })
}

impl Tray {
    fn ask_with_menu(&self) -> Option<TrayRequest> {
        let menu = Menu::showing(&TrayStatus::of(&self.state));
        let window = self.window.handle();
        let mut pointer = POINT::default();
        let chosen = unsafe {
            GetCursorPos(&mut pointer);
            SetForegroundWindow(window);
            let chosen = TrackPopupMenu(
                menu.handle,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                pointer.x,
                pointer.y,
                0,
                window,
                null(),
            );
            PostMessageW(window, WM_NULL, 0, 0);
            chosen
        };
        menu.request_for(chosen)
    }
}

struct Menu {
    handle: HMENU,
    requests: Vec<TrayRequest>,
}

impl Menu {
    fn showing(status: &TrayStatus) -> Self {
        let mut menu = Self {
            handle: unsafe { CreatePopupMenu() },
            requests: Vec::new(),
        };
        let top = menu.handle;
        menu.add(
            top,
            status.play_action.label(),
            TrayRequest::PerformPlayAction,
            status.play_action_is_available,
        );
        if !status.recent_games.is_empty() {
            let games = unsafe { CreatePopupMenu() };
            for game in &status.recent_games {
                menu.add(
                    games,
                    &game.title,
                    TrayRequest::JoinGame(game.place_id),
                    true,
                );
            }
            let availability = if status.can_join_games { 0 } else { MF_GRAYED };
            let title = null_terminated("Recent games");
            unsafe { AppendMenuW(top, MF_POPUP | availability, games as usize, title.as_ptr()) };
        }
        menu.add_separator();
        menu.add(top, tr("Show the launcher"), TrayRequest::OpenHome, true);
        menu.add(top, tr("Settings"), TrayRequest::OpenSettings, true);
        menu.add_separator();
        menu.add(top, tr("Quit"), TrayRequest::Quit, true);
        menu
    }

    fn add(&mut self, menu: HMENU, label: &str, request: TrayRequest, is_available: bool) {
        self.requests.push(request);
        let label = null_terminated(without_mnemonics(label));
        let availability = if is_available { 0 } else { MF_GRAYED };
        unsafe {
            AppendMenuW(
                menu,
                MF_STRING | availability,
                self.requests.len(),
                label.as_ptr(),
            )
        };
    }

    fn add_separator(&self) {
        unsafe { AppendMenuW(self.handle, MF_SEPARATOR, 0, null()) };
    }

    fn request_for(&self, chosen: i32) -> Option<TrayRequest> {
        let position = usize::try_from(chosen).ok()?.checked_sub(1)?;
        self.requests.get(position).copied()
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { DestroyMenu(self.handle) };
        }
    }
}

fn without_mnemonics(label: &str) -> String {
    label.replace('&', "&&")
}
