use super::bound_rows::named_choice_row;
#[cfg(target_os = "linux")]
use crate::backend;
use crate::localization::tr;
use crate::state::AppState;
use adw::prelude::*;
#[cfg(target_os = "linux")]
use gtk::glib;

pub fn language_row(state: &AppState) -> adw::ComboRow {
    let row = named_choice_row(
        state,
        "language",
        "available-languages",
        tr("Language"),
        None,
    );
    #[cfg(target_os = "linux")]
    restart_when_the_language_changes(&row, state);
    #[cfg(not(target_os = "linux"))]
    row.set_subtitle(tr("Changes the next time ProBlox starts"));
    row
}

#[cfg(target_os = "linux")]
fn restart_when_the_language_changes(row: &adw::ComboRow, state: &AppState) {
    state.follow_properties(
        &["busy", "running"],
        glib::clone!(
            #[weak]
            row,
            move |state| row.set_subtitle(if can_restart(state) {
                tr("ProBlox reopens in the new language")
            } else {
                tr("Changes the next time ProBlox starts")
            })
        ),
    );
    state.connect_language_notify(|state| {
        let state = state.clone();
        glib::idle_add_local_once(move || {
            if can_restart(&state) {
                backend::restart_into_settings(&state);
            }
        });
    });
}

#[cfg(target_os = "linux")]
fn can_restart(state: &AppState) -> bool {
    !state.busy() && !state.running()
}
