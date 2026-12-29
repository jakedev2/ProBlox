use crate::backend::{self, MissingDiscordAccess};
use crate::components::command_dialog::show_command_dialog;
use crate::localization::{tr, tr_format};

pub fn ask_for_discord_access_when_turned_on(row: &adw::SwitchRow) {
    row.connect_active_notify(|row| {
        if row.is_active()
            && let Some(missing) = backend::missing_discord_access()
        {
            show_discord_access_dialog(row, &missing);
        }
    });
}

fn show_discord_access_dialog(row: &adw::SwitchRow, missing: &MissingDiscordAccess) {
    let found = if missing.discords.is_empty() {
        tr("No Discord app is open, so the command covers all supported ones. Open yours and try again to cover just that one.")
            .to_owned()
    } else {
        tr_format!(
            "{app} is open, but Flatpak blocks the connection.",
            app = missing.discords.join(tr(" and "))
        )
    };

    show_command_dialog(
        row,
        tr("Grant access to Discord"),
        &tr_format!(
            "{found} Paste this into a terminal, then reopen ProBlox:",
            found = found
        ),
        &missing.command,
    );
}
