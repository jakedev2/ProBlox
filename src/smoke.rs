use anyhow::Context;
use gtk::glib;
use gtk::prelude::*;
use std::time::Duration;

const SCREENSHOT_ATTEMPTS: u32 = 50;

pub fn schedule_if_requested(app: &impl IsA<gtk::Application>, state: &crate::state::AppState) {
    if std::env::var_os("XYLARBLOX_SMOKE_TEST").is_none() {
        return;
    }
    if let Ok(theme) = std::env::var("XYLARBLOX_SMOKE_THEME") {
        let state = state.clone();
        let selected: crate::theme::Theme =
            serde_json::from_value(theme.into()).expect("Unknown smoke theme");
        glib::timeout_add_local_once(Duration::from_millis(450), move || {
            state.set_theme(selected)
        });
    }
    let screenshot = std::env::var_os("XYLARBLOX_SCREENSHOT");
    let page = std::env::var("XYLARBLOX_SMOKE_PAGE").ok();
    let application = app.clone().upcast::<gtk::Application>();

    let wait_for_covers = cfg!(windows) && page.as_deref() == Some("home");
    let overlay_requested = cfg!(windows) && page.as_deref() == Some("overlay");
    glib::timeout_add_local_once(
        Duration::from_millis(300),
        glib::clone!(
            #[weak]
            application,
            move || {
                #[cfg(windows)]
                if page.as_deref() == Some("overlay") {
                    gtk::prelude::ActionGroupExt::activate_action(
                        &application,
                        "game-overlay",
                        None,
                    );
                    return;
                }
                if let Some(page) = page {
                    show_page(&application, &page);
                }
            }
        ),
    );

    let Some(screenshot) = screenshot else {
        glib::timeout_add_local_once(Duration::from_secs(2), move || application.quit());
        return;
    };

    if let Some(distance) = std::env::var("XYLARBLOX_SMOKE_SCROLL")
        .ok()
        .and_then(|distance| distance.parse::<f64>().ok())
    {
        glib::timeout_add_local_once(
            Duration::from_millis(700),
            glib::clone!(
                #[weak]
                application,
                move || {
                    for window in application.windows() {
                        scroll_down(window.upcast_ref(), distance);
                    }
                }
            ),
        );
    }

    glib::spawn_future_local(async move {
        glib::timeout_future(Duration::from_millis(
            if wait_for_covers || overlay_requested {
                4500
            } else {
                900
            },
        ))
        .await;
        for attempts_left in (0..SCREENSHOT_ATTEMPTS).rev() {
            let result = application
                .windows()
                .into_iter()
                .find(|window| {
                    window.is_visible()
                        && (!overlay_requested || window.has_css_class("game-overlay"))
                })
                .context("No window is open")
                .and_then(|window| save_screenshot(&window, &screenshot));
            match result {
                Ok(()) => break,
                Err(error) if attempts_left == 0 => eprintln!("Screenshot failed: {error:#}"),
                Err(_) => glib::timeout_future(Duration::from_millis(100)).await,
            }
        }
        application.quit();
    });
}

fn scroll_down(widget: &gtk::Widget, distance: f64) {
    if let Some(scrolled) = widget.downcast_ref::<gtk::ScrolledWindow>()
        && scrolled.is_mapped()
    {
        scrolled.vadjustment().set_value(distance);
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        scroll_down(&current, distance);
        child = current.next_sibling();
    }
}

fn show_page(app: &gtk::Application, path: &str) {
    for window in app.windows() {
        let mut container: gtk::Widget = window.upcast();
        for name in path.split('/') {
            let Some(stack) = find_view_stack(&container) else {
                break;
            };
            stack.set_visible_child_name(name);
            let Some(page) = stack.visible_child() else {
                break;
            };
            container = page;
        }
    }
}

fn find_view_stack(widget: &gtk::Widget) -> Option<adw::ViewStack> {
    if let Some(stack) = widget.downcast_ref::<adw::ViewStack>() {
        return Some(stack.clone());
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(found) = find_view_stack(&current) {
            return Some(found);
        }
        child = current.next_sibling();
    }
    None
}

fn save_screenshot(window: &gtk::Window, path: &std::ffi::OsStr) -> anyhow::Result<()> {
    let widget: gtk::Widget = window
        .child()
        .map_or_else(|| window.clone().upcast(), |child| child.upcast());
    let (width, height) = (widget.width(), widget.height());
    anyhow::ensure!(width > 0 && height > 0, "The window has not been laid out");
    let paintable = gtk::WidgetPaintable::new(Some(&widget));
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(&snapshot, f64::from(width), f64::from(height));
    let node = snapshot
        .to_node()
        .context("The window produced no render node")?;
    let renderer = window
        .native()
        .and_then(|surface| surface.renderer())
        .context("The window has no renderer")?;
    let viewport = gtk::graphene::Rect::new(0.0, 0.0, width as f32, height as f32);
    renderer
        .render_texture(&node, Some(&viewport))
        .save_to_png(path)?;
    Ok(())
}
