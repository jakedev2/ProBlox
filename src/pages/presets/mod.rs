use crate::backend::presets;
use crate::components::file_row::{Pick, button_for};
use crate::localization::tr;
use crate::state::{AppState, CursorStyle};
use adw::prelude::*;
use gtk::{Align, Orientation, glib};
use std::path::Path;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Sky,
    Cursor,
    Wheel,
}

impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::Sky => tr("Skies"),
            Self::Cursor => tr("Cursors"),
            Self::Wheel => tr("Emote wheels"),
        }
    }

    fn active(self, state: &AppState) -> String {
        match self {
            Self::Sky => state.sky_preset(),
            Self::Wheel => state.wheel_preset(),
            Self::Cursor => match state.cursor_style() {
                CursorStyle::Stock => String::new(),
                CursorStyle::PurpleCross => "purple".into(),
                CursorStyle::Dot => "dot".into(),
                CursorStyle::Custom => state.custom_cursor(),
            },
        }
    }

    fn select(self, state: &AppState, key: &str) {
        match self {
            Self::Sky => state.set_sky_preset(key),
            Self::Wheel => state.set_wheel_preset(key),
            Self::Cursor => state.set_cursor_style(match key {
                "" => CursorStyle::Stock,
                "purple" => CursorStyle::PurpleCross,
                "dot" => CursorStyle::Dot,
                path => {
                    state.set_custom_cursor(path);
                    CursorStyle::Custom
                }
            }),
        }
    }

    fn items(self) -> [(&'static str, &'static str); 3] {
        let default = ("", tr("Default"));
        match self {
            Self::Sky => [default, ("aurora", tr("Aurora")), ("sunset", tr("Sunset"))],
            Self::Cursor => [
                default,
                ("purple", tr("Purple crosshair")),
                ("dot", tr("Dot")),
            ],
            Self::Wheel => [default, ("ice", tr("Glacier")), ("prism", tr("Prism"))],
        }
    }
}

fn preview(kind: Kind, key: &'static str) -> gtk::Widget {
    if kind == Kind::Cursor {
        let area = gtk::DrawingArea::new();
        area.set_draw_func(move |_, c, w, h| {
            c.translate(w as f64 / 2., h as f64 / 2.);
            c.set_source_rgb(1., 1., 1.);
            match key {
                "purple" => {
                    c.set_source_rgb(0.75, 0.44, 1.);
                    c.set_line_width(4.);
                    c.move_to(-14., 0.);
                    c.line_to(14., 0.);
                    c.move_to(0., -14.);
                    c.line_to(0., 14.);
                    let _ = c.stroke();
                }
                "dot" => {
                    c.arc(0., 0., 5., 0., std::f64::consts::TAU);
                    let _ = c.fill();
                }
                _ => {
                    c.move_to(-10., -14.);
                    c.line_to(12., 3.);
                    c.line_to(3., 4.);
                    c.line_to(8., 14.);
                    c.line_to(3., 16.);
                    c.line_to(-2., 6.);
                    c.line_to(-9., 12.);
                    c.close_path();
                    let _ = c.fill();
                }
            }
        });
        return area.upcast();
    }
    let pixels = if kind == Kind::Sky {
        presets::sky_preview(key)
    } else {
        presets::wheel(key, 160)
    };
    let art = gtk::Picture::for_paintable(&gtk::gdk::Texture::for_pixbuf(&pixels));
    art.set_content_fit(if kind == Kind::Sky {
        gtk::ContentFit::Cover
    } else {
        gtk::ContentFit::Contain
    });
    if kind == Kind::Wheel {
        art.set_margin_top(5);
        art.set_margin_bottom(5);
    }
    art.upcast()
}

fn imported(state: &AppState, kind: Kind) -> gtk::Button {
    let pick = if kind == Kind::Sky {
        Pick::Folder
    } else {
        Pick::File(&["png"])
    };
    let button = button_for(
        pick,
        glib::clone!(
            #[weak]
            state,
            move |path| {
                let state = state.clone();
                presets::validate(path, kind == Kind::Sky, move |result| match result {
                    Ok(path) => kind.select(&state, &path),
                    Err(error) => state.report_error(&format!("{error:#}")),
                });
            }
        ),
    );
    button.set_tooltip_text(Some(if kind == Kind::Sky {
        tr("Choose a folder with six square images named bk, dn, ft, lf, rt and up")
    } else {
        tr("Choose a PNG image")
    }));
    button
}

fn card(state: &AppState, kind: Kind, item: Option<(&'static str, &'static str)>) -> gtk::Button {
    let button = match item {
        Some((key, _)) => {
            let button = gtk::Button::new();
            button.connect_clicked(glib::clone!(
                #[weak]
                state,
                move |_| kind.select(&state, key)
            ));
            button
        }
        None => imported(state, kind),
    };
    button.add_css_class("flat");
    button.add_css_class("preset-card");
    button.set_valign(Align::Fill);
    let content = gtk::Box::new(Orientation::Vertical, 6);
    let frame = gtk::Overlay::builder()
        .height_request(72)
        .overflow(gtk::Overflow::Hidden)
        .css_classes(["preset-art"])
        .build();
    let hint = if kind == Kind::Sky {
        tr("Import folder")
    } else {
        tr("Import PNG")
    };
    if let Some((key, _)) = item {
        frame.add_overlay(&preview(kind, key));
    } else {
        let plus = gtk::Label::builder()
            .label("+")
            .css_classes(["preset-add"])
            .build();
        frame.add_overlay(&plus);
        let picture = gtk::Picture::builder()
            .can_shrink(true)
            .content_fit(if kind == Kind::Sky {
                gtk::ContentFit::Cover
            } else {
                gtk::ContentFit::Contain
            })
            .build();
        frame.add_overlay(&picture);
        let properties: &[&str] = match kind {
            Kind::Sky => &["sky-preset"],
            Kind::Wheel => &["wheel-preset"],
            Kind::Cursor => &["cursor-style", "custom-cursor"],
        };
        state.follow_properties(
            properties,
            glib::clone!(
                #[weak]
                picture,
                #[weak]
                plus,
                move |state| {
                    let value = kind.active(state);
                    picture.set_paintable(gtk::gdk::Paintable::NONE);
                    plus.set_visible(true);
                    if !Path::new(&value).is_absolute() {
                        return;
                    }
                    presets::preview(
                        value,
                        glib::clone!(
                            #[weak]
                            picture,
                            #[weak]
                            plus,
                            #[weak]
                            state,
                            move |path, texture| {
                                if kind.active(&state) == path {
                                    picture.set_paintable(Some(&texture));
                                    plus.set_visible(false);
                                }
                            }
                        ),
                    );
                }
            ),
        );
    }
    let caption = gtk::Label::builder()
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(15)
        .build();
    let check = gtk::Label::builder()
        .label("✓")
        .css_classes(["preset-check"])
        .halign(Align::End)
        .valign(Align::Start)
        .build();
    frame.add_overlay(&check);
    content.append(&frame);
    content.append(&caption);
    button.set_child(Some(&content));
    state.follow_properties(
        &[
            "cursor-style",
            "custom-cursor",
            "sky-preset",
            "wheel-preset",
        ],
        glib::clone!(
            #[weak]
            button,
            #[weak]
            check,
            #[weak]
            caption,
            move |state| {
                let value = kind.active(state);
                let active = match item {
                    Some((key, name)) => {
                        caption.set_label(name);
                        key == value
                    }
                    None => {
                        let custom = !kind.items().iter().any(|(key, _)| *key == value);
                        let label = if custom {
                            Path::new(&value)
                                .file_name()
                                .and_then(|f| f.to_str())
                                .unwrap_or(hint)
                        } else {
                            hint
                        };
                        caption.set_label(label);
                        custom
                    }
                };
                check.set_visible(active);
                if active {
                    button.add_css_class("chosen")
                } else {
                    button.remove_css_class("chosen")
                }
            }
        ),
    );
    button
}

pub fn page(state: &AppState) -> gtk::Widget {
    let body = gtk::Box::new(Orientation::Vertical, 10);
    body.add_css_class("preset-page");
    let header = gtk::Box::new(Orientation::Horizontal, 14);
    let title = gtk::Box::new(Orientation::Vertical, 3);
    title.set_hexpand(true);
    title.append(
        &gtk::Label::builder()
            .label(tr("Presets"))
            .xalign(0.)
            .css_classes(["title-1"])
            .build(),
    );
    title.append(
        &gtk::Label::builder()
            .label(tr("Your selections apply the next time you launch Roblox."))
            .wrap(true)
            .xalign(0.)
            .css_classes(["dim-label"])
            .build(),
    );
    header.append(&title);
    let reset = gtk::Button::builder()
        .label(tr("Reset all"))
        .valign(Align::Center)
        .css_classes(["pill"])
        .build();
    reset.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| {
            for kind in [Kind::Sky, Kind::Cursor, Kind::Wheel] {
                kind.select(&state, "");
            }
            state.set_floating_cursor("");
        }
    ));
    header.append(&reset);
    body.append(&header);
    for kind in [Kind::Sky, Kind::Cursor, Kind::Wheel] {
        let heading = gtk::Box::new(Orientation::Horizontal, 8);
        heading.append(
            &gtk::Label::builder()
                .label(kind.title())
                .hexpand(true)
                .xalign(0.)
                .css_classes(["heading"])
                .build(),
        );
        if kind == Kind::Cursor {
            let floating = button_for(
                Pick::File(&["png"]),
                glib::clone!(
                    #[weak]
                    state,
                    move |path| {
                        let state = state.clone();
                        presets::validate(path, false, move |result| match result {
                            Ok(path) => state.set_floating_cursor(path),
                            Err(e) => state.report_error(&format!("{e:#}")),
                        });
                    }
                ),
            );
            floating.set_label(tr("Floating cursor"));
            floating.add_css_class("floating-picker");
            floating.set_tooltip_text(Some(tr("Choose a separate PNG for the floating cursor")));
            let clear = gtk::Button::builder()
                .css_classes(["flat"])
                .icon_name("edit-clear-symbolic")
                .tooltip_text(tr("Clear"))
                .build();
            clear.connect_clicked(glib::clone!(
                #[weak]
                state,
                move |_| state.set_floating_cursor("")
            ));
            state.follow_properties(
                &["floating-cursor"],
                glib::clone!(
                    #[weak]
                    clear,
                    #[weak]
                    floating,
                    move |state| {
                        let path = state.floating_cursor();
                        clear.set_visible(!path.is_empty());
                        floating.set_label(
                            Path::new(&path)
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or(tr("Floating cursor")),
                        );
                    }
                ),
            );
            heading.append(&floating);
            heading.append(&clear);
        }
        body.append(&heading);
        let grid = gtk::Box::builder().homogeneous(true).spacing(14).build();
        for item in kind.items() {
            grid.append(&card(state, kind, Some(item)));
        }
        grid.append(&card(state, kind, None));
        body.append(&grid);
    }
    let clamp = adw::Clamp::builder()
        .maximum_size(910)
        .tightening_threshold(740)
        .child(&body)
        .build();
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&clamp)
        .build()
        .upcast()
}
