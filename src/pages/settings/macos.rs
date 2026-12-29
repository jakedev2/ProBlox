use crate::localization::tr;
use crate::state::{AppState, Theme};
use adw::prelude::*;

pub fn settings_page(state: &AppState) -> gtk::Widget {
    let stack = adw::ViewStack::builder()
        .hexpand(true)
        .vexpand(true)
        .build();
    let general = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let group = adw::PreferencesGroup::builder().title("ProBlox").build();
    group.add(&super::bound_rows::choice_row::<Theme>(
        state,
        "theme",
        tr("App theme"),
    ));
    group.add(&super::language::language_row(state));
    general.append(&group);
    general.append(&super::displays::display_group());
    stack.add_titled_with_icon(
        &crate::utils::scrollable(&general),
        Some("general"),
        tr("General"),
        "preferences-system-symbolic",
    );
    stack.add_titled_with_icon(
        &crate::utils::scrollable(&super::roblox_settings::roblox_settings_section(state)),
        Some("roblox"),
        "Roblox",
        "video-display-symbolic",
    );
    crate::shell::settings(&stack, || {})
}
