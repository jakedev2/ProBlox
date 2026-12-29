use crate::backend::{self, Suggestion};
use crate::localization::tr;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

pub fn windows_checkup_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Worth a look in Windows"))
        .description(tr(
            "Settings that can cost you FPS. ProBlox shows them and leaves them to you.",
        ))
        .build();
    let rows: Rc<RefCell<Vec<adw::ActionRow>>> = Rc::default();
    show_suggestions(&group, &rows, state);

    group.connect_realize(glib::clone!(
        #[strong]
        state,
        move |group| {
            let Some(window) = group.root().and_downcast::<gtk::Window>() else {
                return;
            };
            window.connect_is_active_notify(glib::clone!(
                #[weak]
                group,
                #[strong]
                rows,
                #[strong]
                state,
                move |window| {
                    if window.is_active() {
                        show_suggestions(&group, &rows, &state);
                    }
                }
            ));
        }
    ));
    group
}

fn show_suggestions(
    group: &adw::PreferencesGroup,
    rows: &RefCell<Vec<adw::ActionRow>>,
    state: &AppState,
) {
    for row in rows.borrow_mut().drain(..) {
        group.remove(&row);
    }
    let suggestions = backend::suggestions_for_windows();
    let shown: Vec<adw::ActionRow> = if suggestions.is_empty() {
        vec![
            adw::ActionRow::builder()
                .title(tr("Nothing to improve here"))
                .build(),
        ]
    } else {
        suggestions
            .iter()
            .map(|suggestion| suggestion_row(state, suggestion))
            .collect()
    };
    for row in &shown {
        group.add(row);
    }
    rows.replace(shown);
}

fn suggestion_row(state: &AppState, suggestion: &Suggestion) -> adw::ActionRow {
    let button = gtk::Button::builder()
        .label(tr("Open"))
        .valign(gtk::Align::Center)
        .build();
    let page = suggestion.settings_page;
    button.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| backend::open_windows_settings(&state, page)
    ));
    let row = adw::ActionRow::builder()
        .title(&suggestion.title)
        .subtitle(suggestion.explanation)
        .use_markup(false)
        .build();
    row.add_suffix(&button);
    row
}
