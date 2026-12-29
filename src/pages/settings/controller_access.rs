use super::bound_rows::number_row;
use crate::backend;
use crate::components::command_dialog::show_command_dialog;
use crate::localization::tr;
use crate::state::AppState;
use crate::utils::is_running_in_flatpak;
use adw::prelude::*;
use gtk::glib;

pub fn connected_controllers_row() -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(tr("Connected controllers"))
        .use_markup(false)
        .build();
    row.connect_map(|row| {
        let controllers = backend::connected_controllers();
        row.set_subtitle(&if controllers.is_empty() {
            tr("None right now. Plug one in or pair it before you start Roblox.").to_owned()
        } else {
            controllers.join(", ")
        });
    });
    row
}

pub fn deadzone_row(state: &AppState) -> adw::SpinRow {
    let row = number_row(
        state,
        "controller-deadzone",
        tr("Stick deadzone (%)"),
        0..=backend::WIDEST_DEADZONE,
        1,
    );
    row.connect_map(glib::clone!(
        #[weak]
        state,
        move |row| {
            let is_supported = backend::controller_deadzone_is_supported(&state);
            row.set_sensitive(is_supported);
            row.set_subtitle(if is_supported {
                tr("Raise it if your character walks by itself. 0 is off")
            } else {
                tr("This needs a newer Rosemary. Update it, then come back here.")
            });
        }
    ));
    row
}

pub fn controller_access_row() -> Option<adw::SwitchRow> {
    if !is_running_in_flatpak() {
        return None;
    }

    let row = adw::SwitchRow::builder()
        .title(tr("Controllers"))
        .subtitle(tr("Flatpak hides controllers until you grant access."))
        .active(backend::controller_access_is_granted())
        .build();

    row.connect_active_notify(|row| {
        if let Some(command) = backend::controller_access_command(row.is_active()) {
            show_controller_access_dialog(row, row.is_active(), &command);
        }
    });

    Some(row)
}

fn show_controller_access_dialog(row: &adw::SwitchRow, allow_controllers: bool, command: &str) {
    let (heading, body) = if allow_controllers {
        (
            tr("Grant access to controllers"),
            tr("Paste this into a terminal, then reopen ProBlox to play with a controller:"),
        )
    } else {
        (
            tr("Revoke access to controllers"),
            tr("Paste this into a terminal to hide your devices again, then reopen ProBlox:"),
        )
    };

    show_command_dialog(row, heading, body, command);
}
