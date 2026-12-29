use super::{column, scrolling};
use crate::components::custom_ui::person_details::action;
use crate::localization::tr;
use crate::pages::settings::roblox_settings_section;
use crate::state::AppState;
use adw::prelude::*;

const WIDEST: i32 = 860;

pub fn settings(state: &AppState) -> gtk::Widget {
    let launcher_settings = action(tr("ProBlox settings"));
    launcher_settings.add_css_class("quiet");
    launcher_settings.set_halign(gtk::Align::Start);
    launcher_settings.set_action_name(Some("app.show-settings"));

    let content = column();
    content.append(&launcher_settings);
    content.append(&roblox_settings_section(state));
    let clamp = adw::Clamp::builder()
        .maximum_size(WIDEST)
        .halign(gtk::Align::Fill)
        .child(&content)
        .build();
    scrolling(&clamp).upcast()
}
