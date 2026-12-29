use crate::backend::{self, roblox_web};
use crate::localization::{tr, translatable};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const SIGN_IN_FIRST: &str = translatable(
    "Your games, friends and avatar come from your Roblox account, so this menu needs you to sign in first. Roblox's own sign-in page opens, and this menu comes back when you're done. ProBlox never sees your password, and your session is only sent to roblox.com.",
);
const ALLOW_THE_SAVED_SESSION: &str = translatable(
    "You're already signed in to Roblox on this computer. This menu needs that session to show your games, friends and avatar. It's only ever sent to roblox.com.",
);

pub fn sign_in_prompt(state: &AppState) -> gtk::Box {
    let text = super::message("");
    text.set_vexpand(false);
    text.set_max_width_chars(56);
    let main_action = button("primary");
    main_action.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| {
            state.set_custom_ui_sign_in(true);
            if state.signed_in() {
                roblox_web::refresh_people(&state);
            } else {
                backend::sign_in_to_roblox(&state);
            }
        }
    ));
    let sign_in_again = button("primary");
    sign_in_again.add_css_class("quiet");
    sign_in_again.set_label(tr("Sign in again"));
    sign_in_again.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::sign_in_to_roblox(&state)
    ));

    let prompt = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .vexpand(true)
        .hexpand(true)
        .css_classes(["sign-in-prompt"])
        .build();
    prompt.append(&text);
    prompt.append(&main_action);
    prompt.append(&sign_in_again);
    super::follow_while_alive(
        &prompt,
        state,
        &["signed-in", "custom-ui-sign-in", "roblox-people-problem"],
        glib::clone!(
            #[weak]
            text,
            #[weak]
            main_action,
            #[weak]
            sign_in_again,
            move |_, state| {
                let problem = state.roblox_people_problem();
                let (message, action) = if !state.signed_in() {
                    (tr(SIGN_IN_FIRST), tr("Sign in to Roblox"))
                } else if !state.custom_ui_sign_in() {
                    (tr(ALLOW_THE_SAVED_SESSION), tr("Continue"))
                } else if problem.is_empty() {
                    (tr("Asking Roblox…"), "")
                } else {
                    (problem.as_str(), tr("Try again"))
                };
                text.set_label(message);
                main_action.set_label(action);
                main_action.set_visible(!action.is_empty());
                sign_in_again.set_visible(action == tr("Try again"));
            }
        ),
    );
    prompt
}

fn button(class: &str) -> gtk::Button {
    gtk::Button::builder()
        .css_classes([class])
        .halign(gtk::Align::Center)
        .build()
}
