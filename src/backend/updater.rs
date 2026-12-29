mod appimage;
mod install_kind;
mod release;
pub mod version;

use super::background::{run_quietly, run_task};
use crate::localization::{tr, tr_format};
use crate::state::AppState;
use install_kind::InstallKind;
use release::AvailableUpdate;
use std::cell::{Cell, RefCell};
use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const RELEASE_PAGES: &str = "https://github.com/jakedev2/ProBlox/releases/tag/v";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const VARIABLES_THE_APPIMAGE_RUNTIME_SETS: [&str; 4] = ["APPIMAGE", "APPDIR", "ARGV0", "OWD"];

thread_local! {
    static INSTALL_KIND: InstallKind = InstallKind::detect();
    static AVAILABLE_UPDATE: RefCell<Option<AvailableUpdate>> = const { RefCell::new(None) };
    static CHECKING: Cell<bool> = const { Cell::new(false) };
}

pub fn initialize(state: &AppState) {
    match INSTALL_KIND.with(Clone::clone) {
        InstallKind::AppImage(_) | InstallKind::Other => check(state),
        InstallKind::Flatpak => {
            state.set_update_status(tr("Flatpak keeps this copy up to date"));
        }
    }
}

pub fn looks_for_updates() -> bool {
    INSTALL_KIND.with(|kind| *kind != InstallKind::Flatpak)
}

pub fn running_appimage() -> Option<PathBuf> {
    match INSTALL_KIND.with(Clone::clone) {
        InstallKind::AppImage(appimage) => Some(appimage),
        InstallKind::Flatpak | InstallKind::Other => None,
    }
}

pub fn check(state: &AppState) {
    if !looks_for_updates() || CHECKING.replace(true) {
        return;
    }
    state.set_update_status(tr("Looking for updates…"));

    let state = state.clone();
    run_quietly(
        || release::newest_after(CURRENT_VERSION),
        move |newest| {
            match newest {
                Ok(Some(update)) => {
                    state.set_update_status(tr_format!(
                        "{version} is out",
                        version = update.version
                    ));
                    state.set_available_update(update.version.clone());
                    AVAILABLE_UPDATE.replace(Some(update));
                }
                Ok(None) => {
                    state.set_update_status(tr("You have the newest version"));
                    state.set_available_update("");
                    AVAILABLE_UPDATE.replace(None);
                }
                Err(error) => {
                    eprintln!("{error:#}");
                    state.set_update_status(tr("The update check failed"));
                }
            }
            CHECKING.set(false);
        },
    );
}

pub fn install(state: &AppState) {
    match INSTALL_KIND.with(Clone::clone) {
        InstallKind::AppImage(appimage) => replace_appimage(state, appimage),
        InstallKind::Other => open_release_page(state),
        InstallKind::Flatpak => {}
    }
}

fn open_release_page(state: &AppState) {
    let version = state.available_update();
    if version.is_empty() {
        return;
    }
    let state = state.clone();
    gtk::UriLauncher::new(&format!("{RELEASE_PAGES}{version}")).launch(
        gtk::Window::NONE,
        gtk::gio::Cancellable::NONE,
        move |opened| {
            if let Err(error) = opened {
                state.report_error(&error.to_string());
            }
        },
    );
}

fn replace_appimage(state: &AppState, running_appimage: PathBuf) {
    if state.busy() || state.running() {
        state.report_error(tr(
            "Updating has to wait until Roblox is closed and ProBlox is idle.",
        ));
        return;
    }
    let Some(update) = AVAILABLE_UPDATE.with_borrow(Clone::clone) else {
        return;
    };

    let appimage_to_restart = running_appimage.clone();
    run_task(
        state,
        move |progress| appimage::replace(&update, &running_appimage, progress),
        move |state, ()| {
            let error = replace_this_process(state, &appimage_to_restart, &[]);
            state.report_error(&format!(
                "The update is in place, but the restart failed ({error}). Reopen ProBlox to switch to it."
            ));
        },
    );
}

pub fn restart_into_settings(state: &AppState) {
    let executable = running_appimage().map_or_else(std::env::current_exe, Ok);
    let error = match executable {
        Ok(executable) => replace_this_process(state, &executable, &["--settings"]),
        Err(error) => error,
    };
    state.report_error(&tr_format!(
        "ProBlox couldn't restart ({error}). Close it and open it again to see the change.",
        error = error
    ));
}

fn replace_this_process(state: &AppState, executable: &Path, arguments: &[&str]) -> io::Error {
    state.save_pending_changes();
    let mut command = Command::new(executable);
    command.args(arguments);
    for variable in VARIABLES_THE_APPIMAGE_RUNTIME_SETS {
        command.env_remove(variable);
    }
    command.exec()
}
