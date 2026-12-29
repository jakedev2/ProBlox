use super::bound_rows::{choice_row, named_choice_row, number_entry, switch_row};
use super::controller_access::{connected_controllers_row, controller_access_row, deadzone_row};
use super::mangohud::mangohud_row;
use crate::backend;
use crate::localization::tr;
use crate::state::{AppState, CommandKey, PresentationMode, Renderer, SwapInterval, TitleBar};
use adw::prelude::*;

pub fn graphics_group(state: &AppState) -> adw::PreferencesGroup {
    let renderer_row = choice_row::<Renderer>(state, "renderer", tr("Renderer"));

    state
        .bind_property("vr", &renderer_row, "sensitive")
        .invert_boolean()
        .sync_create()
        .build();

    state
        .bind_property("vr", &renderer_row, "subtitle")
        .transform_to(|_, vr: bool| Some(renderer_subtitle(vr)))
        .sync_create()
        .build();

    let gpu_row = named_choice_row(state, "gpu", "available-gpus", "GPU", None);
    gpu_row.set_subtitle(tr("Which graphics card renders the game."));

    let presentation_mode_row =
        choice_row::<PresentationMode>(state, "presentation-mode", tr("Vulkan frame pacing"));
    presentation_mode_row.set_subtitle(tr("Immediate gives the lowest delay without V-Sync."));

    let swap_interval_row =
        choice_row::<SwapInterval>(state, "opengl-swap-interval", tr("OpenGL frame pacing"));
    swap_interval_row.set_subtitle(tr("The same choice for the OpenGL renderer."));

    state
        .bind_property("renderer", &presentation_mode_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer != Renderer::OpenGl))
        .sync_create()
        .build();

    state
        .bind_property("renderer", &swap_interval_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer != Renderer::Metal))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr("Graphics"))
        .description(tr("How frames get from Roblox to your screen."))
        .build();
    group.add(&renderer_row);
    group.add(&gpu_row);
    group.add(&presentation_mode_row);
    group.add(&swap_interval_row);
    group.add(&refresh_rate_row(state));
    group.add(&mangohud_row(state));

    group
}

fn renderer_subtitle(vr: bool) -> &'static str {
    if vr {
        tr("VR needs OpenGL. Turn off Play in VR to change this.")
    } else {
        tr(
            "Automatic uses OpenGL on the built-in AMD graphics that run faster with it, and Metal elsewhere.",
        )
    }
}

pub fn input_group(state: &AppState) -> adw::PreferencesGroup {
    let title_bar_row = choice_row::<TitleBar>(state, "title-bar", tr("Title bar"));
    title_bar_row.set_subtitle(tr("Mac-style puts Roblox's menus in the title bar."));

    let menu_bar_row = switch_row(state, "show-menu-bar", tr("Roblox menus"));
    menu_bar_row.set_subtitle(tr(
        "Roblox, Edit and Window. Shortcuts work even without them.",
    ));

    let command_key_row = choice_row::<CommandKey>(state, "command-key", tr("Command key"));
    command_key_row.set_subtitle(tr("Acts as ⌘ inside Roblox."));

    let ctrl_for_edit_shortcuts_row =
        switch_row(state, "ctrl-for-edit-shortcuts", tr("Edit with Ctrl"));
    ctrl_for_edit_shortcuts_row.set_subtitle(tr(
        "Copy, paste, cut, undo, redo and select all work as on Linux.",
    ));

    let plain_ctrl_click_row = switch_row(state, "plain-ctrl-click", tr("Plain Ctrl+click"));
    plain_ctrl_click_row.set_subtitle(tr("Stops Ctrl+click from turning into a right click."));

    state
        .bind_property("command-key", &ctrl_for_edit_shortcuts_row, "sensitive")
        .transform_to(|_, command_key: CommandKey| Some(command_key != CommandKey::Ctrl))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr("Keyboard, mouse &amp; window"))
        .description(tr("How Roblox reacts to your keys, mouse and desktop."))
        .build();
    group.add(&title_bar_row);
    group.add(&menu_bar_row);
    group.add(&command_key_row);
    group.add(&ctrl_for_edit_shortcuts_row);
    group.add(&plain_ctrl_click_row);
    group.add(&web_window_row(state));
    group.add(&web_compositing_row(state));
    group.add(&connected_controllers_row());
    group.add(&deadzone_row(state));
    if let Some(controller_access_row) = controller_access_row() {
        group.add(&controller_access_row);
    }

    group
}

fn web_window_row(state: &AppState) -> adw::SwitchRow {
    let row = switch_row(state, "web-window", tr("Web pages in their own window"));
    let is_installed = backend::web_window_is_installed();
    row.set_sensitive(is_installed);
    row.set_subtitle(if is_installed {
        tr("Helps when pages inside Roblox freeze or stay empty. Needs ProBlox's Rosemary.")
    } else {
        tr("Not part of this build of ProBlox.")
    });
    row
}

fn web_compositing_row(state: &AppState) -> adw::SwitchRow {
    let row = switch_row(state, "web-compositing", tr("Composite web pages"));
    row.set_subtitle(tr("Helps when pages inside Roblox flicker or stay empty."));
    row
}

pub fn refresh_rate_row(state: &AppState) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(tr("Refresh rate (Hz)"))
        .subtitle(tr("Guest display rate. Automatic follows Player limits above 60 FPS. Studio, VR and lower limits use the monitor."))
        .build();
    row.add_suffix(&number_entry(state, "refresh-rate", tr("Automatic")));

    row
}
