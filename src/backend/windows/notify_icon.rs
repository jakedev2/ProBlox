use super::text::{copy_shortened, null_terminated};
use crate::utils::APP_ICON_PNG;
use std::io;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_USER, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFY_ICON_MESSAGE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, CreateWindowExW, DestroyIcon, DestroyWindow, GetSystemMetrics, HICON,
    LR_DEFAULTCOLOR, RegisterClassW, SM_CXSMICON, SM_CYSMICON, WM_APP, WNDCLASSW, WNDPROC,
};

pub const ICON_CLICKED: u32 = WM_APP + 1;

const CLASS_THAT_IGNORES_MESSAGES: &str = "STATIC";
const CLASS_THAT_HANDLES_MESSAGES: &str = "XylarBloxTray";
const ICON_FORMAT_VERSION: u32 = 0x0003_0000;

pub struct HiddenWindow(HWND);

impl HiddenWindow {
    pub fn without_messages() -> io::Result<Self> {
        Self::create(CLASS_THAT_IGNORES_MESSAGES)
    }

    pub fn handling_messages_with(procedure: WNDPROC) -> io::Result<Self> {
        Self::for_class(CLASS_THAT_HANDLES_MESSAGES, procedure)
    }

    pub(super) fn for_class(class_name: &str, procedure: WNDPROC) -> io::Result<Self> {
        let name = null_terminated(class_name);
        let class = WNDCLASSW {
            lpfnWndProc: procedure,
            hInstance: unsafe { GetModuleHandleW(null()) },
            lpszClassName: name.as_ptr(),
            ..Default::default()
        };
        unsafe { RegisterClassW(&class) };
        Self::create(class_name)
    }

    pub fn handle(&self) -> HWND {
        self.0
    }

    fn create(class: &str) -> io::Result<Self> {
        let class = null_terminated(class);
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        if window.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(window))
        }
    }
}

impl Drop for HiddenWindow {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.0) };
    }
}

pub struct NotifyIcon {
    window: HWND,
    picture: HICON,
}

impl NotifyIcon {
    pub fn add(window: &HiddenWindow, tip: &str) -> io::Result<Self> {
        let icon = Self {
            window: window.handle(),
            picture: app_picture()?,
        };
        icon.show(tip)?;
        Ok(icon)
    }

    pub fn show(&self, tip: &str) -> io::Result<()> {
        self.send(NIM_ADD, |data| {
            data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            copy_shortened(tip, &mut data.szTip);
        })
    }

    pub fn change_tip(&self, tip: &str) -> io::Result<()> {
        self.send(NIM_MODIFY, |data| {
            data.uFlags = NIF_TIP;
            copy_shortened(tip, &mut data.szTip);
        })
    }

    pub fn show_message(&self, title: &str, body: &str) -> io::Result<()> {
        self.send(NIM_MODIFY, |data| {
            data.uFlags = NIF_INFO;
            data.dwInfoFlags = NIIF_USER;
            copy_shortened(title, &mut data.szInfoTitle);
            copy_shortened(body, &mut data.szInfo);
        })
    }

    fn send(
        &self,
        message: NOTIFY_ICON_MESSAGE,
        describe: impl FnOnce(&mut NOTIFYICONDATAW),
    ) -> io::Result<()> {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window,
            uID: 1,
            uCallbackMessage: ICON_CLICKED,
            hIcon: self.picture,
            ..Default::default()
        };
        describe(&mut data);
        if unsafe { Shell_NotifyIconW(message, &data) } == 0 {
            Err(io::Error::other("The taskbar didn't take the icon"))
        } else {
            Ok(())
        }
    }
}

impl Drop for NotifyIcon {
    fn drop(&mut self) {
        let _ = self.send(NIM_DELETE, |_| {});
        unsafe { DestroyIcon(self.picture) };
    }
}

fn app_picture() -> io::Result<HICON> {
    let picture = unsafe {
        CreateIconFromResourceEx(
            APP_ICON_PNG.as_ptr(),
            APP_ICON_PNG.len() as u32,
            1,
            ICON_FORMAT_VERSION,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        )
    };
    if picture.is_null() {
        Err(io::Error::last_os_error())
    } else {
        Ok(picture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_accepts_the_app_icon_and_the_hidden_window() {
        let picture = app_picture().unwrap();
        unsafe { DestroyIcon(picture) };
        assert!(!HiddenWindow::without_messages().unwrap().handle().is_null());
    }
}
