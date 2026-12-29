use super::bound_rows::switch_row;
use crate::backend::{self, NeuralRenderingReadiness};
use crate::localization::{tr, translatable};
use crate::state::AppState;
use adw::prelude::*;
use gtk::{gio, glib};

const WHAT_IT_DOES: &str = translatable(
    "NVIDIA's neural rendering redraws light and materials on the finished picture. It's about looks, not FPS: expect fewer frames and more delay. It works on Gamescope's picture, so nothing inside Roblox is changed.",
);

pub fn neural_rendering_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("DLSS 5 (EXPERIMENTAL)"))
        .description(tr(WHAT_IT_DOES))
        .build();

    let enable = switch_row(state, "neural-rendering", tr("Use DLSS 5"));
    show_readiness(&enable, state);
    state.connect_properties_notify(
        &["available-gpus", "gamescope", "launch-wrapper", "vr"],
        glib::clone!(
            #[weak]
            enable,
            move |state| show_readiness(&enable, state)
        ),
    );
    enable.connect_map(glib::clone!(
        #[strong]
        state,
        move |enable| show_readiness(enable, &state)
    ));
    group.add(&enable);
    group.add(&project_row());
    group
}

fn show_readiness(enable: &adw::SwitchRow, state: &AppState) {
    let readiness = backend::neural_rendering_readiness(state);
    enable.set_subtitle(match readiness {
        NeuralRenderingReadiness::NeedsNvidia => tr("Only for NVIDIA RTX graphics cards"),
        NeuralRenderingReadiness::UnreachableFromFlatpak => tr("Not available in the Flatpak"),
        NeuralRenderingReadiness::NeedsLayer => tr("Install DLSS5VKLayer first"),
        NeuralRenderingReadiness::NeedsGamescope => tr("Turn on Play inside Gamescope first"),
        NeuralRenderingReadiness::Ready => tr("Start the DLSS5VKLayer helper before you play"),
    });
    enable.set_sensitive(readiness == NeuralRenderingReadiness::Ready || state.neural_rendering());
}

fn project_row() -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(tr("Get DLSS5VKLayer"))
        .subtitle(tr(
            "Made by bmitch87, not by ProBlox or NVIDIA. You also need NVIDIA's own files, which neither project includes",
        ))
        .activatable(true)
        .build();
    row.add_suffix(&gtk::Image::from_icon_name("adw-external-link-symbolic"));
    row.connect_activated(|row| {
        let window = row.root().and_downcast::<gtk::Window>();
        gtk::UriLauncher::new(backend::NEURAL_RENDERING_PAGE).launch(
            window.as_ref(),
            gio::Cancellable::NONE,
            |opened| {
                if let Err(error) = opened {
                    eprintln!("Couldn't open the DLSS5VKLayer page: {error}");
                }
            },
        );
    });
    row
}
