mod client_page;
#[cfg(windows)]
mod discover;
#[cfg(target_os = "linux")]
mod join_box;
mod logs_button;
#[cfg_attr(target_os = "macos", path = "macos_play_button.rs")]
mod play_button;
mod playtime_label;
mod status_label;

use crate::state::{AppState, Client};
use adw::prelude::*;
use client_page::client_page;
use gtk::glib;

pub fn home_page(state: &AppState) -> gtk::Widget {
    let clients = adw::ViewStack::builder().vexpand(true).build();
    for client in Client::ALL {
        clients.add_titled(
            &client_page(state, client),
            Some(client.page_name()),
            client.short_name(),
        );
    }
    clients.set_visible_child_name(state.selected_client().page_name());
    clients.connect_visible_child_name_notify(glib::clone!(
        #[weak]
        state,
        move |clients| {
            let shown_client = clients
                .visible_child_name()
                .and_then(|name| Client::with_page_name(&name));
            if let Some(client) = shown_client {
                state.set_selected_client(client);
            }
        }
    ));

    let switcher = adw::InlineViewSwitcher::builder()
        .stack(&clients)
        .halign(gtk::Align::Center)
        .build();

    #[cfg(windows)]
    {
        let content = gtk::Overlay::builder().child(&clients).build();
        let lens = crate::components::glass_lens::wrap(&switcher, state, 10.);
        lens.set_halign(gtk::Align::Center);
        lens.set_valign(gtk::Align::Start);
        state
            .bind_property("home-header-height", &lens, "margin-top")
            .transform_to(|_, height: i32| Some(height + 14))
            .sync_create()
            .build();
        switcher.add_css_class("client-tabs");
        content.add_overlay(&lens);
        content.upcast()
    }
    #[cfg(not(windows))]
    {
        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .build();
        let lens = crate::components::glass_lens::wrap(&switcher, state, 10.0);
        lens.set_margin_top(16);
        lens.set_halign(gtk::Align::Center);
        content.append(&lens);
        content.append(&clients);

        content.upcast()
    }
}
