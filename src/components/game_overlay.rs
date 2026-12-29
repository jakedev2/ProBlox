use crate::backend::overlay::{self, Meter, Shortcut};
use crate::components::icon::app_icon;
use crate::localization::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;
use gtk::{Align, Orientation, gio, glib};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

const SAMPLES: usize = 60;

fn metric(row: &gtk::Box, name: &str) -> gtk::Label {
    let group = gtk::Box::new(Orientation::Vertical, 1);
    let number = gtk::Label::builder()
        .label("—")
        .css_classes(["metric"])
        .build();
    group.append(&number);
    let caption = gtk::Label::builder()
        .label(name)
        .css_classes(["caption"])
        .build();
    group.append(&caption);
    row.append(&group);
    number
}

fn option(parent: &gtk::Box, state: &AppState, title: &str, property: &str) {
    let row = gtk::Box::new(Orientation::Horizontal, 12);
    row.append(
        &gtk::Label::builder()
            .label(title)
            .xalign(0.)
            .hexpand(true)
            .build(),
    );
    let switch = gtk::Switch::new();
    state
        .bind_property(property, &switch, "active")
        .bidirectional()
        .sync_create()
        .build();
    row.append(&switch);
    parent.append(&row);
}

fn tool(icon: &str, tip: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tip)
        .css_classes(["flat"])
        .build()
}

fn time_text(seconds: u64) -> String {
    if seconds < 3600 {
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    } else {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    }
}

pub fn initialize(app: &adw::Application, state: &AppState) {
    let window = gtk::Window::builder()
        .title("ProBlox Overlay")
        .decorated(false)
        .application(app)
        .hide_on_close(true)
        .resizable(false)
        .css_classes(["game-overlay"])
        .build();
    let root = gtk::Box::new(Orientation::Vertical, 10);
    root.add_css_class("overlay-body");
    window.set_child(Some(&root));
    let header = gtk::Box::new(Orientation::Horizontal, 6);
    let drag = gtk::WindowHandle::new();
    drag.set_child(Some(&header));
    root.append(&drag);
    header.append(&app_icon(Client::Player, 26));
    let title = gtk::Label::builder()
        .label("ProBlox")
        .xalign(0.)
        .hexpand(true)
        .max_width_chars(19)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["heading"])
        .build();
    header.append(&title);
    let compact = tool("view-restore-symbolic", tr("Compact view"));
    let close = tool("window-close-symbolic", tr("Close"));
    header.append(&compact);
    header.append(&close);
    close.connect_clicked(glib::clone!(
        #[weak]
        window,
        move |_| window.set_visible(false)
    ));

    let panel = gtk::Box::new(Orientation::Vertical, 10);
    panel.set_width_request(338);
    let tabs = gtk::Stack::new();
    let switcher = gtk::StackSwitcher::builder()
        .stack(&tabs)
        .halign(Align::Center)
        .build();
    panel.append(&switcher);
    panel.append(&tabs);
    let overview = gtk::Box::new(Orientation::Vertical, 12);
    overview.add_css_class("overlay-card");
    tabs.add_titled(&overview, Some("overview"), tr("Overview"));
    let metrics = gtk::Box::builder().spacing(10).homogeneous(true).build();
    overview.append(&metrics);
    let cpu = metric(&metrics, "CPU");
    let ram = metric(&metrics, tr("Memory"));
    let elapsed = metric(&metrics, tr("Session"));
    let samples = Rc::new(RefCell::new(VecDeque::<f64>::new()));
    let graph = gtk::DrawingArea::builder().content_height(56).build();
    graph.set_draw_func(glib::clone!(
        #[strong]
        samples,
        move |_, context, w, h| {
            let data = samples.borrow();
            let step = w as f64 / SAMPLES as f64;
            let height = h as f64;
            for i in 0..SAMPLES {
                let value = i.checked_sub(SAMPLES - data.len()).map_or(0., |i| data[i]);
                let bar = (height * value / 100.).max(2.);
                if value > 80. {
                    context.set_source_rgb(1., 0.52, 0.25)
                } else if value > 0. {
                    context.set_source_rgb(0.68, 0.79, 0.99)
                } else {
                    context.set_source_rgb(0.32, 0.32, 0.34)
                }
                context.rectangle(step * i as f64, height - bar, step - 1.5, bar);
                let _ = context.fill();
            }
        }
    ));
    let history = gtk::Box::new(Orientation::Vertical, 4);
    history.append(&graph);
    history.append(
        &gtk::Label::builder()
            .label(tr("Roblox CPU usage · 60 seconds"))
            .xalign(0.)
            .css_classes(["caption"])
            .build(),
    );
    state
        .bind_property("overlay-graph", &history, "visible")
        .sync_create()
        .build();
    overview.append(&history);
    let settings = gtk::Box::new(Orientation::Vertical, 12);
    settings.add_css_class("overlay-card");
    tabs.add_titled(&settings, Some("settings"), tr("Settings"));
    option(&settings, state, tr("Show clock"), "overlay-clock");
    option(&settings, state, tr("Show CPU history"), "overlay-graph");
    let row = gtk::Box::new(Orientation::Horizontal, 12);
    row.append(
        &gtk::Label::builder()
            .label(tr("Corner"))
            .xalign(0.)
            .hexpand(true)
            .build(),
    );
    let corner = gtk::DropDown::from_strings(&[
        tr("Top right"),
        tr("Top left"),
        tr("Bottom right"),
        tr("Bottom left"),
    ]);
    state
        .bind_property("overlay-corner", &corner, "selected")
        .sync_create()
        .bidirectional()
        .build();
    row.append(&corner);
    settings.append(&row);
    let hint = gtk::Label::builder()
        .css_classes(["caption"])
        .wrap(true)
        .max_width_chars(42)
        .build();
    panel.append(&hint);
    root.append(&panel);
    let mini = gtk::Label::builder()
        .visible(false)
        .css_classes(["heading"])
        .build();
    root.append(&mini);
    let clock = gtk::Label::builder().css_classes(["caption"]).build();
    state
        .bind_property("overlay-clock", &clock, "visible")
        .sync_create()
        .build();
    root.append(&clock);
    let reposition = glib::clone!(
        #[weak]
        window,
        #[weak]
        state,
        move || {
            glib::timeout_add_local_once(Duration::from_millis(80), move || {
                if window.is_visible() {
                    overlay::position(&window, state.overlay_corner());
                }
            });
        }
    );
    window.connect_map({
        let reposition = reposition.clone();
        move |_| reposition()
    });
    state.connect_overlay_corner_notify({
        let reposition = reposition.clone();
        move |_| reposition()
    });
    compact.connect_clicked(glib::clone!(
        #[weak]
        panel,
        #[weak]
        mini,
        move |button| {
            let small = panel.is_visible();
            panel.set_visible(!small);
            mini.set_visible(small);
            button.set_icon_name(if small {
                "view-fullscreen-symbolic"
            } else {
                "view-restore-symbolic"
            });
            reposition();
        }
    ));

    let toggle = gio::SimpleAction::new("game-overlay", None);
    toggle.connect_activate(glib::clone!(
        #[strong]
        window,
        move |_, _| {
            if window.is_visible() {
                window.set_visible(false)
            } else {
                window.present()
            }
        }
    ));
    app.add_action(&toggle);
    let started = Rc::new(Cell::new(None::<Instant>));
    let shortcut = RefCell::new(None::<Shortcut>);
    state.follow_properties(
        &["running", "running-client", "roblox-graphics-started"],
        glib::clone!(
            #[weak]
            window,
            #[weak]
            hint,
            #[strong]
            started,
            #[strong]
            samples,
            move |state| {
                let active = state.is_running(Client::Player) && state.roblox_graphics_started();
                if active && started.get().is_none() {
                    started.set(Some(Instant::now()));
                    samples.borrow_mut().clear();
                    match Shortcut::register() {
                        Ok(hotkey) => {
                            shortcut.replace(Some(hotkey));
                            hint.set_label(tr("Ctrl+Shift+O  ·  Toggle overlay"));
                        }
                        Err(_) => {
                            hint.set_label(tr("Shortcut in use. Open the overlay from Home."))
                        }
                    }
                } else if !active {
                    if started.take().is_some() {
                        window.set_visible(false)
                    }
                    shortcut.take();
                    hint.set_label(tr("Start a game, then press Ctrl+Shift+O"));
                }
            }
        ),
    );
    let meter = Rc::new(Meter::default());
    window.connect_unmap(glib::clone!(
        #[strong]
        meter,
        #[strong]
        samples,
        move |_| {
            meter.reset();
            samples.borrow_mut().clear();
        }
    ));
    let update = Rc::new(glib::clone!(
        #[weak]
        window,
        #[weak]
        state,
        #[weak]
        graph,
        #[weak]
        title,
        #[weak]
        cpu,
        #[weak]
        ram,
        #[weak]
        clock,
        #[weak]
        elapsed,
        #[weak]
        mini,
        move || {
            if !window.is_visible() {
                return;
            }
            let place = state.current_place();
            let history = state.server_history();
            let name = history
                .0
                .iter()
                .find(|g| g.place_id == place)
                .map(|g| g.title());
            title.set_label(name.as_deref().unwrap_or("ProBlox"));
            let sample = started.get().and_then(|_| meter.sample());
            let usage = sample.as_ref().and_then(|s| s.cpu);
            let memory = sample.and_then(|s| s.memory_mib);
            cpu.set_label(&usage.map_or("—".into(), |v| format!("{v:.0}%")));
            ram.set_label(&memory.map_or("—".into(), |v| {
                if v < 1024 {
                    format!("{v} MiB")
                } else {
                    format!("{:.1} GiB", v as f64 / 1024.)
                }
            }));
            elapsed.set_label(
                &started
                    .get()
                    .map_or("—".into(), |time| time_text(time.elapsed().as_secs())),
            );
            mini.set_label(&format!(
                "CPU {}    {}    {}",
                cpu.label(),
                ram.label(),
                elapsed.label()
            ));
            if let Ok(local) = glib::DateTime::now_local()
                && let Ok(text) = local.format("%H:%M:%S")
            {
                clock.set_label(&text)
            }
            if let Some(value) = usage {
                let mut data = samples.borrow_mut();
                if data.len() >= SAMPLES {
                    data.pop_front();
                }
                data.push_back(value);
                graph.queue_draw();
            }
        }
    ));
    window.connect_map({
        let update = update.clone();
        move |_| update()
    });
    glib::timeout_add_local(Duration::from_secs(1), move || {
        update();
        glib::ControlFlow::Continue
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_duration_includes_hours_when_needed() {
        assert_eq!(time_text(65), "01:05");
        assert_eq!(time_text(3672), "1:01:12");
    }
}
