use crate::backend;
use crate::components::command_dialog::show_command_dialog;
use crate::localization::tr;
use adw::prelude::*;

pub fn butter_access_row() -> Option<adw::ActionRow> {
    let command = backend::missing_butter_access()?;

    let button = gtk::Button::builder()
        .label(tr("Instructions"))
        .valign(gtk::Align::Center)
        .build();
    let row = adw::ActionRow::builder()
        .title(tr("Using Butter?"))
        .subtitle(tr(
            "Flatpak keeps Butter's runners hidden until you grant access.",
        ))
        .build();
    row.add_suffix(&button);

    button.connect_clicked(move |button| {
        show_command_dialog(
            button,
            tr("Grant access to Butter's runners"),
            tr("Paste this into a terminal, then reopen ProBlox to see Butter's runners:"),
            &command,
        );
    });

    Some(row)
}
