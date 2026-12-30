use crate::components::settings_search::settings_search;
use crate::theme::Theme;
use adw::prelude::*;
use gtk::glib;

#[cfg(windows)]
pub fn round_window(window: &adw::ApplicationWindow, content: &impl IsA<gtk::Widget>) {
    window.add_css_class("problox-window");
    content.add_css_class("problox-frame");
    content.set_overflow(gtk::Overflow::Hidden);
}

pub fn navigation(pages: &adw::ViewStack, state: &crate::state::AppState) -> adw::HeaderBar {
    let header = adw::HeaderBar::new();
    header.add_css_class("app-header");
    let switcher = adw::ViewSwitcher::builder()
        .stack(pages)
        .policy(adw::ViewSwitcherPolicy::Wide)
        .build();
    header.set_title_widget(Some(&crate::components::glass_lens::wrap(
        &switcher, state, 16.0,
    )));
    header.set_show_start_title_buttons(false);
    header.set_show_end_title_buttons(false);
    header.pack_start(&crate::components::window_controls::controls());
    header
}

pub fn settings(stack: &adw::ViewStack, fill_sections: impl Fn() + 'static) -> gtk::Widget {
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    let search = settings_search(stack, fill_sections);
    search.entry.add_css_class("settings-search");
    let sidebar = adw::ViewSwitcherSidebar::builder()
        .stack(stack)
        .width_request(232)
        .vexpand(true)
        .build();
    let page = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    page.add_css_class("settings-page");
    sidebar.add_css_class("settings-sidebar");
    sidebar.connect_activated(glib::clone!(
        #[weak(rename_to = entry)]
        search.entry,
        move |_| entry.set_text("")
    ));
    let side = gtk::Box::new(gtk::Orientation::Vertical, 0);
    side.append(&search.entry);
    side.append(&sidebar);
    page.append(&side);
    page.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    page.append(&search.content);
    crate::utils::unfocus_on_outside_click(&page);
    page.upcast()
}

pub fn surface(content: &impl IsA<gtk::Widget>, state: &crate::state::AppState) -> gtk::Overlay {
    let backdrop = crate::components::glass::backdrop(state);
    let backgrounds = gtk::Stack::new();
    backgrounds.add_named(
        &crate::components::line_field_backdrop::line_field_backdrop(),
        Some("monochrome"),
    );
    backgrounds.add_named(&backdrop, Some("glass"));
    backgrounds.add_named(
        &crate::components::scenery::scenery_backdrop(state),
        Some("scenery"),
    );
    #[cfg(target_os = "linux")]
    backgrounds.add_named(
        &crate::components::drifting::drifting_with_the_pages(
            &crate::components::video_backdrop::video_backdrop(state),
            state,
        ),
        Some("video"),
    );
    state.follow_properties(
        &["theme", "theme-video"],
        gtk::glib::clone!(
            #[weak]
            backgrounds,
            move |state| {
                backgrounds.set_visible_child_name(match state.theme() {
                    Theme::Monochrome => "monochrome",
                    Theme::MacTahoe | Theme::Noctalia => "glass",
                    #[cfg(target_os = "linux")]
                    theme if theme.is_video() && !state.theme_video().is_empty() => "video",
                    theme if theme.is_video() => "monochrome",
                    _ => "scenery",
                });
            }
        ),
    );
    let overlay = gtk::Overlay::builder().child(&backgrounds).build();
    #[cfg(windows)]
    state
        .bind_property("home-header-height", &backgrounds, "visible")
        .transform_to(|_, height: i32| Some(height == 0))
        .sync_create()
        .build();
    state.follow_properties(
        &["theme"],
        glib::clone!(
            #[weak]
            overlay,
            move |state| {
                for theme in Theme::ALL {
                    overlay.remove_css_class(theme.css_class());
                }
                overlay.add_css_class(state.theme().css_class());
            }
        ),
    );
    overlay.add_overlay(content);
    overlay.set_measure_overlay(content, true);
    crate::components::glass::track_pointer(&overlay);
    overlay
}

#[cfg(target_os = "macos")]
pub fn animate_page(page: &gtk::Widget) {
    if !gtk::Settings::default().is_some_and(|settings| settings.is_gtk_enable_animations()) {
        page.set_opacity(1.0);
        return;
    }
    page.set_opacity(0.0);
    let started = std::time::Instant::now();
    page.add_tick_callback(move |page, _| {
        let t = (started.elapsed().as_secs_f64() / 0.16).min(1.0);
        page.set_opacity(1.0 - (1.0 - t).powi(3));
        if t >= 1.0 {
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
}
