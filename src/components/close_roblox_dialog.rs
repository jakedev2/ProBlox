use crate::localization::tr;
use adw::prelude::*;

const KEEP_PLAYING_RESPONSE: &str = "keep-playing";
const CLOSE_RESPONSE: &str = "close";

pub fn confirm_closing_roblox(parent: &impl IsA<gtk::Widget>, on_confirmed: impl Fn() + 'static) {
    let dialog = adw::AlertDialog::builder()
        .heading(tr("Quit Roblox as well?"))
        .body(tr(
            "A game is still open, and it closes together with ProBlox.",
        ))
        .build();
    dialog.add_response(KEEP_PLAYING_RESPONSE, tr("Back to the game"));
    dialog.add_response(CLOSE_RESPONSE, tr("Quit both"));
    dialog.set_response_appearance(CLOSE_RESPONSE, adw::ResponseAppearance::Destructive);
    dialog.set_close_response(KEEP_PLAYING_RESPONSE);
    dialog.connect_response(Some(CLOSE_RESPONSE), move |_, _| on_confirmed());
    dialog.present(Some(parent));
}
