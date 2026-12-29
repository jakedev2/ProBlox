use crate::backend::{self, Handler};
#[cfg(target_os = "linux")]
use crate::backend::{GameShortcut, Shortcut};
use crate::localization::tr;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;
#[cfg(target_os = "linux")]
use std::cell::RefCell;

pub fn integration_section(state: &AppState) -> gtk::Box {
    let handlers_group = adw::PreferencesGroup::builder()
        .title(tr("Default app"))
        .description(tr("Choose what your system hands over to ProBlox."))
        .build();
    for handler in Handler::ALL {
        handlers_group.add(&handler_row(state, handler));
    }

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    #[cfg(target_os = "linux")]
    {
        section.append(&shortcuts_group(state));
        section.append(&game_shortcuts_group(state));
    }
    section.append(&handlers_group);

    section
}

#[cfg(target_os = "linux")]
fn shortcuts_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Shortcuts"))
        .description(
            tr("Put launchers in your app menu. The Roblox ones skip this window and go right into the game."),
        )
        .build();
    for shortcut in Shortcut::ALL {
        group.add(&shortcut_row(state, shortcut));
    }
    group
}

#[cfg(target_os = "linux")]
fn game_shortcuts_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Game shortcuts"))
        .description(tr("Add one from a game's menu on the Servers page."))
        .build();
    let shown_rows = RefCell::<Vec<adw::ActionRow>>::default();
    group.connect_map(glib::clone!(
        #[strong]
        state,
        move |group| {
            for row in shown_rows.take() {
                group.remove(&row);
            }
            let rows: Vec<adw::ActionRow> = backend::game_shortcuts()
                .into_iter()
                .map(|shortcut| game_shortcut_row(&state, shortcut))
                .collect();
            for row in &rows {
                group.add(row);
            }
            shown_rows.replace(rows);
        }
    ));
    group
}

#[cfg(target_os = "linux")]
fn game_shortcut_row(state: &AppState, shortcut: GameShortcut) -> adw::ActionRow {
    let remove_button = gtk::Button::builder()
        .label(tr("Remove"))
        .valign(gtk::Align::Center)
        .build();
    let row = adw::ActionRow::builder()
        .title(&shortcut.name)
        .use_markup(false)
        .build();
    row.add_suffix(&remove_button);
    remove_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        #[weak]
        row,
        move |_| {
            backend::remove_game_shortcut(&state, &shortcut);
            row.set_visible(backend::has_game_shortcut(shortcut.place_id));
        }
    ));
    row
}

fn handler_row(state: &AppState, handler: Handler) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder()
        .title(handler.title())
        .subtitle(handler.description())
        .active(backend::handler_is_enabled(handler))
        .build();

    row.connect_active_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            if row.is_active() == backend::handler_is_enabled(handler) {
                return;
            }
            backend::set_handler_enabled(&state, handler, row.is_active());
            row.set_active(backend::handler_is_enabled(handler));
        }
    ));

    row
}

#[cfg(target_os = "linux")]
fn shortcut_row(state: &AppState, shortcut: Shortcut) -> adw::ActionRow {
    let button = gtk::Button::builder().valign(gtk::Align::Center).build();

    let entry = shortcut.entry();
    let row = adw::ActionRow::builder()
        .title(&*entry.name)
        .subtitle(&*entry.description)
        .build();
    row.add_suffix(&button);

    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| {
            if backend::has_shortcut(shortcut) {
                backend::remove_shortcut(&state, shortcut);
            } else {
                backend::add_shortcut(&state, shortcut);
            }
            show_whether_added(button, shortcut);
        }
    ));
    show_whether_added(&button, shortcut);

    row
}

#[cfg(target_os = "linux")]
fn show_whether_added(button: &gtk::Button, shortcut: Shortcut) {
    if backend::has_shortcut(shortcut) {
        button.set_label(tr("Remove"));
        button.remove_css_class("suggested-action");
    } else {
        button.set_label(tr("Add"));
        button.add_css_class("suggested-action");
    }
}
