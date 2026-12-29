use super::{Page, UNITS, scrolling};
use crate::components::custom_ui::path_icon::{Icon, path_icon};
use crate::components::custom_ui::person_details::show_details;
use crate::components::custom_ui::remote_picture::remote_picture;
use crate::components::custom_ui::{clear, follow_while_alive, icon_button, label};
use crate::components::icon::app_icon;
use crate::localization::tr;
use crate::state::{AppState, Client, Person, Presence};
use adw::prelude::*;
use gtk::glib;

const NAVIGATION_ICON: f64 = 9.5;
const COLLAPSED: &str = "collapsed";

pub fn sidebar(state: &AppState) -> gtk::Box {
    let sidebar = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .hexpand(false)
        .css_classes(["sidebar"])
        .build();
    sidebar.append(&gtk::WindowHandle::builder().child(&brand(state)).build());
    sidebar.append(&account(state));

    let settings = navigation_button_to(state, Page::Settings);
    for page in Page::ALL {
        if page != Page::Settings {
            sidebar.append(&navigation_button_to(state, page));
        }
    }
    sidebar.append(&online_friends(state));
    sidebar.append(&settings);

    follow_while_alive(
        &sidebar,
        state,
        &["custom-ui-sidebar-collapsed"],
        |sidebar, state| {
            if state.custom_ui_sidebar_collapsed() {
                sidebar.add_css_class(COLLAPSED);
            } else {
                sidebar.remove_css_class(COLLAPSED);
            }
        },
    );
    sidebar
}

fn navigation_button_to(state: &AppState, page: Page) -> gtk::Button {
    let (button, content) = navigation_button(page.icon(), page.title());
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| page.show(&state)
    ));
    follow_while_alive(&button, state, &["custom-ui-page"], move |button, state| {
        if Page::shown_in(state) == page {
            button.add_css_class("active");
        } else {
            button.remove_css_class("active");
        }
    });
    if page == Page::Friends {
        content.append(&request_count(state));
    }
    button
}

fn hide_when_collapsed(widget: &impl IsA<gtk::Widget>, state: &AppState) {
    follow_while_alive(
        widget.upcast_ref::<gtk::Widget>(),
        state,
        &["custom-ui-sidebar-collapsed"],
        |widget, state| widget.set_visible(!state.custom_ui_sidebar_collapsed()),
    );
}

fn brand(state: &AppState) -> gtk::Box {
    let logo = app_icon(Client::Player, UNITS.px(13.0));
    logo.remove_css_class("app-icon");
    let name = label("PROBLOX", "brand-name");
    name.set_hexpand(true);
    hide_when_collapsed(&logo, state);
    hide_when_collapsed(&name, state);
    let collapse = icon_button(
        Icon::Collapse,
        UNITS.px(8.5),
        tr("Show or hide the names"),
        "collapse",
    );
    collapse.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| state.set_custom_ui_sidebar_collapsed(!state.custom_ui_sidebar_collapsed())
    ));
    let brand = gtk::Box::builder().css_classes(["brand"]).build();
    brand.append(&logo);
    brand.append(&name);
    brand.append(&collapse);
    brand
}

fn account(state: &AppState) -> gtk::Box {
    let account = gtk::Box::builder().css_classes(["account"]).build();
    follow_while_alive(
        &account,
        state,
        &["roblox-people", "custom-ui-sidebar-collapsed"],
        |account, state| {
            clear(account);
            let people = state.roblox_people();
            account.set_visible(people.is_loaded());
            account.append(&remote_picture(
                &people.me.headshot_url,
                UNITS.px(20.0),
                UNITS.px(20.0),
                "circle",
            ));
            if state.custom_ui_sidebar_collapsed() {
                return;
            }
            let words = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .valign(gtk::Align::Center)
                .build();
            words.append(&label(&people.me.display_name, "account-name"));
            if let Some(robux) = people.robux {
                let balance = gtk::Box::new(gtk::Orientation::Horizontal, UNITS.px(3.0));
                balance.append(&path_icon(Icon::Robux, UNITS.px(8.0)));
                balance.append(&label(&with_thousands(robux), "robux"));
                balance.set_tooltip_text(Some(tr("Your Robux")));
                words.append(&balance);
            }
            account.append(&words);
        },
    );
    account
}

pub fn with_thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn navigation_button(icon: Icon, name: &str) -> (gtk::Button, gtk::Box) {
    let text = label(name, "navigation-label");
    text.set_hexpand(true);
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    content.append(&path_icon(icon, UNITS.px(NAVIGATION_ICON)));
    content.append(&text);
    let button = gtk::Button::builder()
        .child(&content)
        .tooltip_text(name)
        .css_classes(["navigation"])
        .build();
    (button, content)
}

fn request_count(state: &AppState) -> gtk::Label {
    let count = gtk::Label::builder()
        .css_classes(["count"])
        .valign(gtk::Align::Center)
        .build();
    follow_while_alive(&count, state, &["roblox-people"], |count, state| {
        let requests = state.roblox_people().requests.len();
        count.set_label(&requests.to_string());
        count.set_visible(requests > 0);
    });
    count
}

fn online_friends(state: &AppState) -> gtk::Box {
    let rows = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    let caption = label(tr("Friends online"), "caption-label");
    let list = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .vexpand(true)
        .build();
    list.append(&caption);
    list.append(&scrolling(&rows));
    follow_while_alive(
        &rows,
        state,
        &["roblox-people"],
        glib::clone!(
            #[weak]
            caption,
            move |rows, state| {
                clear(rows);
                let people = state.roblox_people();
                let mut online = people
                    .friends
                    .iter()
                    .filter(|friend| friend.presence.is_online())
                    .peekable();
                caption.set_visible(online.peek().is_some());
                for friend in online {
                    rows.append(&online_friend(state, friend));
                }
            }
        ),
    );
    hide_when_collapsed(&list, state);
    let space = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .vexpand(true)
        .build();
    space.append(&list);
    space
}

fn online_friend(state: &AppState, friend: &Person) -> gtk::Button {
    let words = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .build();
    let name = label(&friend.display_name, "friend-name");
    words.append(&name);
    if matches!(friend.presence, Presence::Playing { .. }) {
        words.append(&label(friend.presence.label(), "friend-game"));
    } else {
        name.add_css_class("idle");
    }
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    content.append(&remote_picture(
        &friend.headshot_url,
        UNITS.px(16.5),
        UNITS.px(16.5),
        "circle",
    ));
    content.append(&words);
    let button = gtk::Button::builder()
        .child(&content)
        .css_classes(["online-friend"])
        .build();
    let friend = friend.clone();
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| show_details(button, &state, &friend)
    ));
    button
}

#[cfg(test)]
mod tests {
    use super::with_thousands;

    #[test]
    fn groups_large_balances() {
        assert_eq!(with_thousands(173), "173");
        assert_eq!(with_thousands(1_234_567), "1,234,567");
    }
}
