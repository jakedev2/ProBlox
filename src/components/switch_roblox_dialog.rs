use crate::localization::{tr, tr_format};
use crate::state::Client;
use adw::prelude::*;

const STAY_RESPONSE: &str = "stay";
const SWITCH_RESPONSE: &str = "switch";

pub fn ask_before_switching(
    parent: &impl IsA<gtk::Widget>,
    running: Client,
    destination: &str,
    on_answer: impl FnOnce(bool) + 'static,
) {
    let running = running.name();
    let dialog = adw::AlertDialog::builder()
        .heading(tr_format!("{running} is already open", running = running))
        .body(tr_format!("ProBlox can close it and open {destination} instead. Whatever you haven't saved is lost.", destination = destination))
        .build();
    dialog.add_response(STAY_RESPONSE, tr("Stay here"));
    dialog.add_response(SWITCH_RESPONSE, tr("Close and open"));
    dialog.set_response_appearance(SWITCH_RESPONSE, adw::ResponseAppearance::Destructive);
    dialog.set_close_response(STAY_RESPONSE);
    dialog.choose(Some(parent), gtk::gio::Cancellable::NONE, move |response| {
        on_answer(response == SWITCH_RESPONSE)
    });
}
