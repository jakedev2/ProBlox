use super::bound_rows::{choice_row, switch_row};
use super::discord_status::discord_group;
#[cfg(target_os = "windows")]
use super::displays::display_group;
#[cfg(target_os = "linux")]
use super::game_mode::game_mode_row;
#[cfg(target_os = "linux")]
use super::gamescope::gamescope_group;
use super::language::language_row;
use super::performance::performance_group;
#[cfg(target_os = "linux")]
use super::rosemary_options::{graphics_group, input_group};
#[cfg(target_os = "linux")]
use super::rosemary_runtime::rosemary_runtime_group;
use super::session::session_group;
use super::support::support_group;
use super::updates::launcher_version_row;
#[cfg(target_os = "linux")]
use super::video_theme::video_theme_rows;
#[cfg(target_os = "linux")]
use super::vkbasalt::vkbasalt_group;
#[cfg(target_os = "windows")]
use super::windows_checkup::windows_checkup_group;
#[cfg(target_os = "windows")]
use super::windows_performance::windows_performance_rows;
use crate::localization::tr;
use crate::state::{AppFont, AppState, LaunchMode, Theme};
use adw::prelude::*;

pub fn general_section(state: &AppState) -> gtk::Box {
    let group = adw::PreferencesGroup::builder().title("ProBlox").build();
    group.add(&choice_row::<Theme>(state, "theme", tr("App theme")));
    #[cfg(target_os = "linux")]
    for row in video_theme_rows(state) {
        group.add(&row);
    }
    let font_row = choice_row::<AppFont>(state, "app-font", tr("Font"));
    font_row.set_subtitle(tr(
        "Wide stretches titles and buttons. Works with every theme",
    ));
    group.add(&font_row);
    group.add(&language_row(state));

    let launch_mode_row = choice_row::<LaunchMode>(state, "launch-mode", tr("On startup"));
    launch_mode_row.set_subtitle(tr("The tray icon always brings you back here"));

    let run_in_background_row = switch_row(state, "run-in-background", tr("Stay in the tray"));
    run_in_background_row.set_subtitle(tr("Closing the window leaves ProBlox running"));

    let advanced_row = switch_row(state, "advanced-settings-visible", tr("Expert options"));
    advanced_row.set_subtitle(tr("Reveals settings that can break things."));

    group.add(&launcher_version_row(state));
    group.add(&launch_mode_row);
    group.add(&run_in_background_row);
    group.add(&advanced_row);

    let performance = performance_group(state);
    #[cfg(target_os = "linux")]
    performance.add(&game_mode_row(state));
    #[cfg(target_os = "windows")]
    for row in windows_performance_rows(state) {
        performance.add(&row);
    }

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);
    section.append(&discord_group(state));
    #[cfg(target_os = "linux")]
    section.append(&rosemary_runtime_group(state));
    section.append(&performance);
    #[cfg(target_os = "windows")]
    section.append(&windows_checkup_group(state));
    #[cfg(target_os = "linux")]
    section.append(&graphics_group(state));
    #[cfg(target_os = "linux")]
    section.append(&vkbasalt_group(state));
    #[cfg(target_os = "linux")]
    section.append(&gamescope_group(state));
    #[cfg(target_os = "linux")]
    section.append(&input_group(state));

    section.append(&session_group(state));
    section.append(&support_group(state));
    #[cfg(target_os = "windows")]
    section.append(&display_group());

    section
}
