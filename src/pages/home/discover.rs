use super::logs_button::logs_button;
use super::playtime_label::playtime_label;
use crate::backend::{
    self,
    catalog::{self, Game},
};
use crate::components::play_action::{PROPERTIES_THAT_DECIDE_PLAY_ACTION, PlayAction};
use crate::localization::{tr, tr_format};
use crate::pages::servers::place_link::{JoinTarget, join_target_in};
use crate::state::{AppState, Client, Favorite};
use adw::prelude::*;
use gtk::{Align, ContentFit, Orientation, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

const HOME_REFRESH_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Clone)]
struct Browser {
    state: AppState,
    hero: gtk::Picture,
    title: gtk::Label,
    author: gtk::Label,
    section: gtk::Label,
    strip: gtk::Box,
    scroll: gtk::ScrolledWindow,
    selected: Rc<Cell<u64>>,
    universe: Rc<Cell<Option<u64>>>,
    favorite: gtk::Button,
    stars: Rc<RefCell<Vec<(u64, gtk::Button)>>>,
    favorites: gtk::ToggleButton,
    generation: Rc<Cell<u64>>,
    home_requested: Rc<Cell<Option<Instant>>>,
}

fn star_icon(size: i32, filled: bool) -> gtk::DrawingArea {
    let icon = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .halign(Align::Center)
        .valign(Align::Center)
        .build();
    icon.set_draw_func(move |area, ctx, w, h| {
        let scale = f64::from(w.min(h)) / 24.;
        ctx.translate(f64::from(w) / 2., f64::from(h) / 2. + scale * 0.8);
        ctx.scale(scale, scale);
        ctx.set_line_join(gtk::cairo::LineJoin::Round);
        ctx.set_line_width(2.);
        let color = area.color();
        ctx.set_source_rgba(
            color.red().into(),
            color.green().into(),
            color.blue().into(),
            color.alpha().into(),
        );
        ctx.move_to(-1.3, -9.);
        for _ in 0..5 {
            ctx.curve_to(-0.7, -10.4, 0.7, -10.4, 1.3, -9.);
            ctx.line_to(3.25, -4.47);
            ctx.rotate(std::f64::consts::TAU / 5.);
            ctx.line_to(-1.3, -9.);
        }
        ctx.close_path();
        if filled || area.parent().is_some_and(|p| p.has_css_class("saved")) {
            let _ = ctx.fill_preserve();
        }
        let _ = ctx.stroke();
    });
    icon
}

fn update_star(star: &gtk::Button, saved: bool) {
    let label = if saved {
        tr("Remove from favorites")
    } else {
        tr("Add to favorites")
    };
    star.set_tooltip_text(Some(label));
    star.update_property(&[gtk::accessible::Property::Label(label)]);
    if saved {
        star.add_css_class("saved")
    } else {
        star.remove_css_class("saved")
    }
    if let Some(icon) = star.child() {
        icon.queue_draw();
    }
}

fn picture() -> gtk::Picture {
    gtk::Picture::builder()
        .content_fit(ContentFit::Cover)
        .can_shrink(true)
        .hexpand(true)
        .vexpand(true)
        .build()
}

fn label(class: &str) -> gtk::Label {
    gtk::Label::builder()
        .xalign(0.)
        .css_classes([class])
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build()
}

pub fn page(state: &AppState) -> gtk::Widget {
    let backdrop = gtk::Overlay::new();
    backdrop.add_css_class("discover");
    let hero = picture();
    crate::components::frost::follow_artwork(&hero, state);
    let glass = |child: &gtk::Widget| crate::components::glass_lens::wrap(child, state, 10.);
    backdrop.add_overlay(&hero);
    let body = gtk::Box::new(Orientation::Vertical, 6);
    body.add_css_class("game-shade");
    backdrop.add_overlay(&body);
    backdrop.set_measure_overlay(&body, true);

    let top = gtk::Box::new(Orientation::Horizontal, 8);
    state
        .bind_property("home-header-height", &top, "margin-top")
        .sync_create()
        .build();
    let icon = crate::components::icon::app_icon(Client::Player, 32);
    top.append(&icon);
    let brand = label("game-brand");
    brand.set_text("ProBlox");
    brand.set_hexpand(true);
    top.append(&brand);
    let logs = logs_button(state);
    logs.set_margin_top(0);
    logs.add_css_class("game-tool");
    top.append(&glass(logs.upcast_ref()));
    let overlay = gtk::Button::builder()
        .label(tr("Overlay"))
        .tooltip_text(tr("Game overlay (Ctrl+Shift+O)"))
        .action_name("app.game-overlay")
        .css_classes(["game-tool"])
        .build();
    top.append(&glass(overlay.upcast_ref()));
    body.append(&top);
    let spacer = gtk::Box::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    body.append(&spacer);

    let title = label("game-title");
    let author = label("game-byline");
    body.append(&title);
    body.append(&author);
    let actions = gtk::Box::new(Orientation::Horizontal, 12);
    actions.set_margin_top(12);
    let play = gtk::Button::builder()
        .css_classes(["game-play", "pill"])
        .build();
    let player = gtk::Button::builder()
        .label(tr("Open Roblox"))
        .css_classes(["game-tool", "pill"])
        .build();
    player.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::play(&state)
    ));
    actions.append(&play);
    let player_glass = glass(player.upcast_ref());
    player
        .bind_property("visible", &player_glass, "visible")
        .sync_create()
        .build();
    actions.append(&player_glass);
    let favorite = gtk::Button::builder()
        .child(&star_icon(23, false))
        .css_classes(["game-tool", "game-star", "flat"])
        .build();
    update_star(&favorite, false);
    actions.append(&glass(favorite.upcast_ref()));
    actions.append(&playtime_label(state));
    actions.append(&crate::components::cancel_button::cancel_button(state));
    body.append(&actions);
    let tools = gtk::Box::new(Orientation::Horizontal, 8);
    tools.set_margin_top(20);
    let section = label("game-section");
    section.set_hexpand(true);
    tools.append(&section);
    let filter = gtk::Box::new(Orientation::Horizontal, 5);
    filter.append(&star_icon(14, true));
    filter.append(&gtk::Label::new(Some(tr("Favorites"))));
    let favorites = gtk::ToggleButton::builder()
        .child(&filter)
        .css_classes(["game-tool", "favorites-filter", "flat"])
        .build();
    tools.append(&glass(favorites.upcast_ref()));
    let search = gtk::SearchEntry::builder()
        .placeholder_text(tr("Search a game or paste a link"))
        .width_request(272)
        .css_classes(["game-search"])
        .build();
    tools.append(&glass(search.upcast_ref()));
    let submit = gtk::Button::builder()
        .icon_name("system-search-symbolic")
        .tooltip_text(tr("Search or join"))
        .css_classes(["game-tool"])
        .build();
    tools.append(&glass(submit.upcast_ref()));
    let strip = gtk::Box::new(Orientation::Horizontal, 14);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&strip)
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .min_content_height(145)
        .propagate_natural_height(true)
        .build();
    for (icon, step) in [("go-previous-symbolic", -1.), ("go-next-symbolic", 1.)] {
        let button = gtk::Button::builder()
            .icon_name(icon)
            .css_classes(["game-tool"])
            .build();
        let adjustment = scroll.hadjustment();
        button.connect_clicked(move |_| adjustment.set_value(adjustment.value() + step * 372.));
        tools.append(&glass(button.upcast_ref()));
    }
    body.append(&tools);
    body.append(&scroll);
    let browser = Browser {
        state: state.clone(),
        hero,
        title,
        author,
        section,
        strip: strip.clone(),
        scroll,
        selected: Rc::default(),
        universe: Rc::default(),
        favorite: favorite.clone(),
        stars: Rc::default(),
        favorites: favorites.clone(),
        generation: Rc::default(),
        home_requested: Rc::default(),
    };
    let selected = browser.selected.clone();
    play.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| {
            let action = PlayAction::for_client(&state, Client::Player);
            if matches!(action, PlayAction::Play(_)) {
                backend::join_game(&state, selected.get());
            } else {
                action.perform(&state)
            }
        }
    ));
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_PLAY_ACTION,
        glib::clone!(
            #[weak]
            play,
            #[weak]
            player,
            #[weak]
            strip,
            #[weak]
            submit,
            #[weak]
            search,
            move |state| {
                let action = PlayAction::for_client(state, Client::Player);
                if play.label().as_deref() != Some(action.label()) {
                    play.set_label(action.label());
                }
                play.set_sensitive(action.is_available(state));
                let idle = !state.busy() && !state.running();
                player.set_visible(matches!(action, PlayAction::Play(_)));
                player.set_sensitive(idle);
                strip.set_sensitive(idle);
                search.set_sensitive(idle);
                submit.set_sensitive(idle);
            }
        ),
    );
    let browser = Rc::new(browser);
    favorite.connect_clicked(glib::clone!(
        #[weak]
        browser,
        move |_| {
            let item = Favorite {
                place: browser.selected.get(),
                title: browser.title.text().to_string(),
                universe: browser.universe.get(),
            };
            browser
                .state
                .set_favorite_games(browser.state.favorite_games().toggle(item));
        }
    ));
    favorites.connect_toggled(glib::clone!(
        #[weak]
        browser,
        #[weak]
        search,
        move |button| {
            if button.is_active() {
                search.set_text("");
                browser.show_favorites();
            } else {
                browser.home();
            }
        }
    ));
    state.connect_favorite_games_notify(glib::clone!(
        #[weak]
        browser,
        move |state| {
            update_star(
                &browser.favorite,
                state.favorite_games().contains(browser.selected.get()),
            );
            if browser.favorites.is_active() {
                browser.show_favorites();
            } else {
                browser.sync_stars();
            }
        }
    ));
    submit.connect_clicked(glib::clone!(
        #[weak]
        search,
        move |_| search.emit_activate()
    ));
    search.connect_activate(glib::clone!(
        #[strong]
        browser,
        move |entry| browser.submit(entry)
    ));
    search.connect_stop_search(|entry| entry.set_text(""));
    search.connect_changed(glib::clone!(
        #[strong]
        browser,
        move |entry| {
            entry.remove_css_class("error");
            if !entry.text().is_empty() {
                browser.favorites.set_active(false);
            } else if !browser.favorites.is_active() {
                browser.home()
            }
        }
    ));
    state.connect_properties_notify(
        &["server-history", "skip-server-history"],
        glib::clone!(
            #[weak]
            browser,
            #[weak]
            search,
            move |_| {
                browser.home_requested.set(None);
                if search.is_mapped() && search.text().is_empty() && !browser.favorites.is_active()
                {
                    browser.home()
                }
            }
        ),
    );
    backdrop.connect_map(move |_| {
        if search.text().is_empty() && !browser.favorites.is_active() {
            browser.home()
        }
    });
    backdrop.upcast()
}

impl Browser {
    fn sync_stars(&self) {
        let saved = self.state.favorite_games();
        for (place, star) in self.stars.borrow().iter() {
            update_star(star, saved.contains(*place));
        }
    }

    fn show_favorites(&self) {
        self.home_requested.set(None);
        self.next();
        self.section.set_text(tr("Saved games"));
        self.strip.set_visible(true);
        let games = catalog::favorites(self.state.favorite_games());
        if games.is_empty() {
            self.stars.borrow_mut().clear();
            while let Some(child) = self.strip.first_child() {
                self.strip.remove(&child);
            }
            self.strip
                .append(&gtk::Label::new(Some(tr("Star a game to save it here."))));
            return;
        }
        self.render(&games);
        self.refresh_details(games);
    }

    fn next(&self) -> u64 {
        let next = self.generation.get() + 1;
        self.generation.set(next);
        next
    }

    fn home(&self) {
        let last_request = self.home_requested.get();
        if last_request.is_some_and(|time| time.elapsed() < HOME_REFRESH_INTERVAL) {
            return;
        }
        self.home_requested.set(Some(Instant::now()));
        let recent = if self.state.skip_server_history() {
            vec![]
        } else {
            self.state
                .server_history()
                .pinned_first()
                .map(|g| (g.place_id, g.title()))
                .collect()
        };
        let games = catalog::home(recent);
        if last_request.is_some() {
            self.refresh_details(games);
        } else {
            self.populate(games, false);
        }
    }

    fn submit(&self, entry: &gtk::SearchEntry) {
        let text = entry.text();
        let text = text.trim();
        if text.is_empty() {
            if self.favorites.is_active() {
                self.show_favorites()
            } else {
                self.home()
            }
            return;
        }
        if let Some(target) = join_target_in(text) {
            match target {
                JoinTarget::Game(0) => entry.add_css_class("error"),
                JoinTarget::Game(id) => backend::join_game(&self.state, id),
                JoinTarget::Link(link) => backend::open_link(&self.state, link),
            }
            return;
        }
        self.home_requested.set(None);
        let lower = text.to_ascii_lowercase();
        if [
            "://",
            "/share",
            "/games/",
            "roblox.com",
            "linkcode=",
            "roblox-player:",
            "ticket=",
        ]
        .iter()
        .any(|part| lower.contains(part))
        {
            entry.add_css_class("error");
            self.section.set_text(tr("Invalid Roblox link"));
            return;
        }
        let request = self.next();
        self.strip.set_visible(false);
        self.section.set_text(tr("Searching…"));
        let browser = self.clone();
        catalog::search(text.to_owned(), move |answer| {
            if browser.generation.get() != request {
                return;
            }
            match answer {
                Ok(games) if games.is_empty() => browser.section.set_text(tr("No games found.")),
                Ok(games) => browser.populate(games, true),
                Err(_) => browser
                    .section
                    .set_text(tr("Roblox didn't answer. Check your connection.")),
            }
        });
    }

    fn populate(&self, games: Vec<Game>, results: bool) {
        self.section.set_text(if results {
            tr("Search results")
        } else if games[0].recent {
            tr("Jump back in")
        } else {
            tr("Discover")
        });
        self.scroll.hadjustment().set_value(0.);
        self.strip.set_visible(true);
        self.render(&games);
        self.refresh_details(games);
    }

    fn refresh_details(&self, games: Vec<Game>) {
        let request = self.next();
        let browser = self.clone();
        catalog::details(games, move |games| {
            if browser.generation.get() == request {
                browser.render(&games)
            }
        });
    }

    fn render(&self, games: &[Game]) {
        self.stars.borrow_mut().clear();
        let saved = self.state.favorite_games();
        while let Some(child) = self.strip.first_child() {
            self.strip.remove(&child)
        }
        let selected = games
            .iter()
            .find(|g| g.place == self.selected.get())
            .unwrap_or(&games[0]);
        self.selected.set(selected.place);
        for (index, game) in games.iter().enumerate() {
            let card = gtk::Button::builder()
                .css_classes(["game-card", "flat"])
                .tooltip_text(&game.title)
                .build();
            let content = gtk::Box::new(Orientation::Vertical, 3);
            let image = picture();
            let frame = gtk::Overlay::builder()
                .width_request(172)
                .height_request(97)
                .overflow(gtk::Overflow::Hidden)
                .css_classes(["game-art", &format!("cover-{}", index % 5)])
                .build();
            let fallback = gtk::Label::builder()
                .label(game.title.chars().next().unwrap_or('?').to_string())
                .css_classes(["game-initial"])
                .build();
            frame.set_child(Some(&fallback));
            frame.add_overlay(&image);
            content.append(&frame);
            let name = label("game-name");
            name.set_max_width_chars(1);
            name.set_text(&game.title);
            content.append(&name);
            let playing = label("game-count");
            playing.set_text(&game.players.map_or_else(
                || {
                    if game.recent {
                        tr("Recently played")
                    } else {
                        "Roblox"
                    }
                    .to_owned()
                },
                |players| tr_format!("{players} playing", players = compact(players)),
            ));
            content.append(&playing);
            card.set_child(Some(&content));
            let place = game.place;
            let tile = gtk::Overlay::builder().child(&card).build();
            let star = gtk::Button::builder()
                .child(&star_icon(17, false))
                .halign(Align::End)
                .valign(Align::Start)
                .css_classes(["card-star", "flat"])
                .build();
            self.stars.borrow_mut().push((place, star.clone()));
            update_star(&star, saved.contains(place));
            let item = Favorite {
                place,
                title: game.title.clone(),
                universe: game.universe,
            };
            star.connect_clicked(glib::clone!(
                #[weak(rename_to=state)]
                self.state,
                move |_| {
                    state.set_favorite_games(state.favorite_games().toggle(item.clone()));
                }
            ));
            tile.add_overlay(&star);
            self.strip.append(&tile);
            card.connect_clicked(glib::clone!(
                #[strong(rename_to=state)]
                self.state,
                move |_| backend::join_game(&state, place)
            ));
            let preview = glib::clone!(
                #[weak(rename_to=strip)]
                self.strip,
                #[weak(rename_to=hero)]
                self.hero,
                #[weak(rename_to=title)]
                self.title,
                #[weak(rename_to=author)]
                self.author,
                #[weak]
                tile,
                #[weak(rename_to=favorite)]
                self.favorite,
                #[weak(rename_to=state)]
                self.state,
                #[strong(rename_to=universe)]
                self.universe,
                #[weak]
                image,
                #[strong(rename_to=selected)]
                self.selected,
                #[strong]
                game,
                move || {
                    selected.set(game.place);
                    universe.set(game.universe);
                    update_star(&favorite, state.favorite_games().contains(game.place));
                    title.set_text(&game.title);
                    author.set_text(&if game.creator.is_empty() {
                        String::from("Roblox")
                    } else {
                        tr_format!("by {creator}", creator = game.creator)
                    });
                    hero.set_paintable(image.paintable().as_ref());
                    let mut child = strip.first_child();
                    while let Some(item) = child {
                        item.remove_css_class("featured");
                        child = item.next_sibling();
                    }
                    tile.add_css_class("featured");
                }
            );
            if place == selected.place {
                preview();
            }
            let motion = gtk::EventControllerMotion::new();
            let enter = preview.clone();
            motion.connect_enter(move |_, _, _| enter());
            tile.add_controller(motion);
            let focus = gtk::EventControllerFocus::new();
            focus.connect_enter(move |_| preview());
            tile.add_controller(focus);
            if let Some(url) = &game.art {
                catalog::images::show(
                    url,
                    glib::clone!(
                        #[weak]
                        image,
                        #[weak(rename_to=hero)]
                        self.hero,
                        #[strong(rename_to=selected)]
                        self.selected,
                        move |texture| {
                            image.set_paintable(Some(texture));
                            if selected.get() == place {
                                hero.set_paintable(Some(texture))
                            }
                        }
                    ),
                );
            }
        }
    }
}

fn compact(players: u64) -> String {
    match players {
        0..=999 => players.to_string(),
        1000..=999999 => format!("{:.1}K", players as f64 / 1000.),
        _ => format!("{:.1}M", players as f64 / 1000000.),
    }
}
