use super::bound_rows::switch_row;
#[cfg(target_os = "linux")]
use super::neural_rendering::neural_rendering_group;
use crate::backend::roblox_web;
use crate::localization::{tr, translatable};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const WHAT_IT_IS: &str = translatable(
    "Play opens a light menu made by ProBlox instead of Roblox's own home. Roblox only starts when you pick a game. Nothing inside Roblox is changed.",
);
const WHAT_RESETTING_DOES: &str = translatable(
    "Restoring makes Play open Roblox again. Resetting also forgets every choice you made in the menu.",
);

pub fn experimental_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&custom_ui_group(state));
    section.append(&undo_group(state));
    #[cfg(target_os = "linux")]
    section.append(&neural_rendering_group(state));
    section.set_margin_bottom(12);
    section
}

fn custom_ui_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Custom Roblox UI (BETA)"))
        .description(tr(WHAT_IT_IS))
        .build();
    let enable = switch_row(state, "custom-ui", tr("Enable Custom UI"));
    enable.set_subtitle(tr("Asks you to sign in to Roblox before it opens"));
    group.add(&enable);

    let sign_in = switch_row(state, "custom-ui-sign-in", tr("Use my Roblox sign-in"));
    sign_in.set_subtitle(
        tr("The menu can't open without it. It's the session Roblox saved here, and it's only sent to roblox.com"),
    );
    only_while_enabled(&sign_in, state);
    group.add(&sign_in);
    state.connect_properties_notify(&["custom-ui", "custom-ui-sign-in"], |state| {
        roblox_web::refresh_people(state);
    });
    group
}

fn undo_group(state: &AppState) -> adw::PreferencesGroup {
    let restore = adw::ButtonRow::builder()
        .title(tr("Restore Original UI"))
        .build();
    restore.connect_activated(glib::clone!(
        #[strong]
        state,
        move |_| state.set_custom_ui(false)
    ));
    only_while_enabled(&restore, state);

    let reset = adw::ButtonRow::builder()
        .title(tr("Reset Configuration"))
        .build();
    reset.connect_activated(glib::clone!(
        #[strong]
        state,
        move |_| state.reset_custom_ui()
    ));

    let group = adw::PreferencesGroup::builder()
        .description(tr(WHAT_RESETTING_DOES))
        .build();
    group.add(&restore);
    group.add(&reset);
    group
}

fn only_while_enabled(widget: &impl IsA<gtk::Widget>, state: &AppState) {
    state
        .bind_property("custom-ui", widget, "sensitive")
        .sync_create()
        .build();
}
