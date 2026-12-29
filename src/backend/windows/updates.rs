#[path = "../updater/release.rs"]
mod release;
#[path = "../updater/version.rs"]
mod version;

use super::background::run_quietly;
use super::shell;
use crate::localization::{tr, tr_format};
use crate::state::AppState;
use std::cell::Cell;

const RELEASE_PAGES: &str = "https://github.com/jakedev2/ProBlox/releases/tag/v";

thread_local! {
    static CHECKING: Cell<bool> = const { Cell::new(false) };
}

pub fn check(state: &AppState) {
    if CHECKING.replace(true) {
        return;
    }
    state.set_update_status(tr("Looking for updates…"));
    let state = state.clone();
    run_quietly(
        || release::newest_after(env!("CARGO_PKG_VERSION")),
        move |newest| {
            match newest {
                Ok(Some(update)) => {
                    state.set_update_status(tr_format!(
                        "{version} is out",
                        version = update.version
                    ));
                    state.set_available_update(update.version);
                }
                Ok(None) => {
                    state.set_update_status(tr("You have the newest version"));
                    state.set_available_update("");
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

pub fn open_release_page(state: &AppState) {
    let version = state.available_update();
    if version.is_empty() {
        return;
    }
    if let Err(error) = shell::open_uri(&format!("{RELEASE_PAGES}{version}")) {
        state.report_error(&format!("{error:#}"));
    }
}
