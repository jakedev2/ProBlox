use crate::backend::video_themes::{
    VIDEO_EXTENSIONS, downloads_can_be_watched, keep, wait_for_download,
};
use crate::components::custom_ui::open_page;
use crate::components::file_row::{Pick, file_row, pick_file_button};
use crate::localization::{tr, tr_format};
use crate::state::{AppState, Theme};
use adw::prelude::*;
use gtk::glib;

pub fn video_theme_rows(state: &AppState) -> [gtk::Widget; 3] {
    let own_video = file_row(
        state,
        "video-theme-file",
        tr("Your video"),
        &[Pick::File(VIDEO_EXTENSIONS)],
    );
    state.follow_properties(
        &["theme"],
        glib::clone!(
            #[weak]
            own_video,
            move |state| own_video.set_visible(state.theme() == Theme::OwnVideo)
        ),
    );
    [
        own_video.upcast(),
        missing_wallpaper_row(state).upcast(),
        problem_row(state).upcast(),
    ]
}

fn missing_wallpaper_row(state: &AppState) -> adw::ActionRow {
    let row = adw::ActionRow::builder().use_markup(false).build();
    let get_button = gtk::Button::builder()
        .label(tr("Get the video"))
        .css_classes(["suggested-action"])
        .valign(gtk::Align::Center)
        .build();
    get_button.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |button| {
            if let Some(wallpaper) = state.theme().wallpaper() {
                wait_for_download(&state);
                open_page(button, wallpaper.page);
            }
        }
    ));
    row.add_suffix(&pick_file_button(
        VIDEO_EXTENSIONS,
        glib::clone!(
            #[weak]
            state,
            move |video| keep(&state, state.theme(), video)
        ),
    ));
    row.add_suffix(&get_button);
    state.follow_properties(
        &[
            "theme",
            "theme-video",
            "theme-video-awaited",
            "video-theme-problem",
        ],
        glib::clone!(
            #[weak]
            row,
            move |state| describe_missing_wallpaper(&row, state)
        ),
    );
    row
}

fn describe_missing_wallpaper(row: &adw::ActionRow, state: &AppState) {
    let theme = state.theme();
    let needs_a_video = state.theme_video().is_empty() || !state.video_theme_problem().is_empty();
    let Some(wallpaper) = theme.wallpaper().filter(|_| needs_a_video) else {
        row.set_visible(false);
        return;
    };
    row.set_title(&tr_format!(
        "{theme} needs its video once ({size} MB)",
        theme = theme.label(),
        size = wallpaper.megabytes
    ));
    row.set_subtitle(if state.theme_video_awaited() {
        tr("Waiting for the download. The theme starts by itself when it's done")
    } else if downloads_can_be_watched() {
        tr("Opens its page on MoeWalls. Press Download there and ProBlox does the rest")
    } else {
        tr("Opens its page on MoeWalls. Download the video there, then pick the file here")
    });
    row.set_visible(true);
}

fn problem_row(state: &AppState) -> adw::ActionRow {
    let problem = adw::ActionRow::builder()
        .css_classes(["warning"])
        .use_markup(false)
        .build();
    state
        .bind_property("video-theme-problem", &problem, "title")
        .sync_create()
        .build();
    state
        .bind_property("video-theme-problem", &problem, "visible")
        .transform_to(|_, problem: String| Some(!problem.is_empty()))
        .sync_create()
        .build();
    problem
}
