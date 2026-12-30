mod shelf;
mod smooth;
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
use shelf::{Layout, Shelf};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::time::{Duration, Instant};

const HOME_REFRESH_INTERVAL: Duration = Duration::from_secs(60);

struct Browser {
    state: AppState,
    hero: gtk::Picture,
    title: gtk::Label,
    author: gtk::Label,
    section: gtk::Label,
    feed: gtk::Box,
    sections: gtk::Box,
    shelves: RefCell<Vec<Rc<Shelf>>>,
    layouts: RefCell<HashMap<String, Layout>>,
    featured: glib::WeakRef<gtk::Overlay>,
    scroll: gtk::ScrolledWindow,
    last_scroll: Cell<Option<Instant>>,
    covers: RefCell<VecDeque<(Game, gtk::gdk::Texture)>>,
    pc_games: RefCell<Vec<(u64, i64)>>,
    categories: RefCell<Vec<(String, Vec<Game>)>>,
    explored_at: Cell<Option<Instant>>,
    selected: Rc<Cell<u64>>,
    universe: Cell<Option<u64>>,
    favorite: gtk::Button,
    favorites: gtk::ToggleButton,
    generation: Cell<u64>,
    home_requested: Cell<Option<Instant>>,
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
    let artwork = gtk::Overlay::new();
    artwork.add_css_class("catalog-artwork");
    let hero = picture();
    crate::components::frost::follow_artwork(&hero, state);
    let glass = |child: &gtk::Widget| crate::components::glass_lens::wrap(child, state, 10.);
    artwork.add_overlay(&hero);
    let shade = gtk::Box::new(Orientation::Vertical, 0);
    shade.add_css_class("catalog-shade");
    artwork.add_overlay(&shade);
    backdrop.add_overlay(&crate::components::catalog_layer::wrap(&artwork));
    let dim = gtk::Box::new(Orientation::Vertical, 0);
    dim.add_css_class("catalog-dim");
    dim.set_can_target(false);
    dim.set_opacity(0.);
    backdrop.add_overlay(&dim);
    let body = gtk::Box::new(Orientation::Vertical, 6);
    body.add_css_class("game-shade");
    backdrop.add_overlay(&body);
    backdrop.set_measure_overlay(&body, true);

    let top = gtk::Box::new(Orientation::Horizontal, 8);
    top.set_margin_end(28);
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
    let feed = gtk::Box::new(Orientation::Vertical, 6);
    feed.set_margin_end(28);
    let scroll = gtk::ScrolledWindow::builder()
        .css_classes(["catalog"])
        .child(&feed)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_height(270)
        .build();
    smooth::install(&scroll);
    body.append(&scroll);
    let body = feed;

    let title = label("game-title");
    let author = label("game-byline");
    title.set_margin_top(112);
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
    tools.set_halign(Align::End);
    tools.set_hexpand(true);
    tools.set_valign(Align::Center);
    let section = label("game-section");
    section.set_visible(false);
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
        .width_request(230)
        .css_classes(["game-search"])
        .build();
    tools.append(&glass(search.upcast_ref()));
    let submit = gtk::Button::builder()
        .icon_name("system-search-symbolic")
        .tooltip_text(tr("Search or join"))
        .css_classes(["game-tool"])
        .build();
    tools.append(&glass(submit.upcast_ref()));
    actions.append(&tools);
    body.append(&section);
    let sections = gtk::Box::new(Orientation::Vertical, 21);
    sections.set_margin_top(14);
    sections.set_margin_bottom(32);
    body.append(&sections);
    let browser = Browser {
        state: state.clone(),
        hero,
        title,
        author,
        section,
        feed: body,
        sections: sections.clone(),
        shelves: RefCell::default(),
        layouts: RefCell::default(),
        featured: glib::WeakRef::new(),
        scroll,
        last_scroll: Cell::new(None),
        covers: RefCell::default(),
        pc_games: RefCell::default(),
        categories: RefCell::default(),
        explored_at: Cell::default(),
        selected: Rc::default(),
        universe: Cell::default(),
        favorite: favorite.clone(),
        favorites: favorites.clone(),
        generation: Cell::default(),
        home_requested: Cell::default(),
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
            sections,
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
                sections.set_sensitive(idle);
                search.set_sensitive(idle);
                submit.set_sensitive(idle);
            }
        ),
    );
    let browser = Rc::new(browser);
    let vertical = browser.scroll.vadjustment();
    let preload_band = Cell::new(0);
    vertical.connect_value_changed(glib::clone!(
        #[weak]
        browser,
        move |adjustment| {
            browser.last_scroll.set(Some(Instant::now()));
            let position = adjustment.value();
            let opacity = (position / 245.).clamp(0., 1.);
            if (dim.opacity() - opacity).abs() > 0.002 {
                dim.set_opacity(opacity);
            }
            let band = (position / 96.) as i32;
            if preload_band.replace(band) != band {
                browser.load_visible();
            }
        }
    ));
    vertical.connect_changed(glib::clone!(
        #[weak]
        browser,
        move |_| browser.load_visible()
    ));
    browser.scroll.hadjustment().connect_changed(glib::clone!(
        #[weak]
        browser,
        move |_| {
            glib::idle_add_local_once(move || {
                for shelf in browser.shelves.borrow().iter() {
                    shelf.layout(&browser);
                }
                browser.load_visible();
            });
        }
    ));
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
                for shelf in browser.shelves.borrow().iter() {
                    shelf.sync_stars(&state.favorite_games());
                }
            }
        }
    ));
    submit.connect_clicked(glib::clone!(
        #[weak]
        search,
        move |_| search.emit_activate()
    ));
    search.connect_activate(glib::clone!(
        #[weak]
        browser,
        move |entry| browser.submit(entry)
    ));
    search.connect_stop_search(|entry| entry.set_text(""));
    search.connect_changed(glib::clone!(
        #[weak]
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
            move |state| {
                if state.skip_server_history() || !state.server_history().has_something_to_forget()
                {
                    browser.pc_games.borrow_mut().clear();
                }
                let was_home = browser.home_requested.take().is_some();
                if was_home && !browser.favorites.is_active() {
                    if search.is_mapped() || !search.text().is_empty() {
                        browser.home();
                    } else {
                        browser.reset();
                    }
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
    fn pc_button(self: &Rc<Self>) -> gtk::Button {
        let empty = self.pc_games.borrow().is_empty();
        let button = gtk::Button::builder()
            .label(if empty { tr("Load from PC") } else { tr("Clear PC games") })
            .tooltip_text(if empty {
                tr("Include games from this Windows user's Roblox Player logs for this session. Game IDs are sent to Roblox for details.")
            } else {
                tr("Remove imported games from Home without deleting log files.")
            })
            .css_classes(["flat", "shelf-more", "pc-recent"])
            .build();
        button.connect_clicked(glib::clone!(
            #[weak(rename_to=browser)]
            self,
            move |button| {
                if browser.state.skip_server_history() {
                    return;
                }
                if !browser.pc_games.borrow().is_empty() {
                    browser.pc_games.borrow_mut().clear();
                    browser.home_requested.set(None);
                    browser.home();
                    return;
                }
                button.set_sensitive(false);
                button.set_label(tr("Loading…"));
                let generation = browser.generation.get();
                catalog::load_from_pc(glib::clone!(
                    #[weak]
                    browser,
                    #[weak]
                    button,
                    move |result| {
                        if browser.generation.get() != generation
                            || browser.state.skip_server_history()
                        {
                            return;
                        }
                        button.set_sensitive(true);
                        match result {
                            Ok(games) if !games.is_empty() => {
                                browser.pc_games.replace(games);
                                browser.layouts.borrow_mut().remove(tr("Recently Played"));
                                browser.home_requested.set(None);
                                browser.home();
                            }
                            Ok(_) => button.set_label(tr("No games found · Retry")),
                            Err(_) => button.set_label(tr("Logs unavailable · Retry")),
                        }
                    }
                ));
            }
        ));
        button
    }

    fn reset(&self) -> u64 {
        self.home_requested.set(None);
        self.generation.set(self.generation.get() + 1);
        self.section.set_visible(false);
        self.shelves.borrow_mut().clear();
        self.featured.set(None);
        while let Some(child) = self.sections.first_child() {
            self.sections.remove(&child);
        }
        self.scroll.vadjustment().set_value(0.);
        self.generation.get()
    }

    fn message(&self, text: &str) {
        self.section.set_text(text);
        self.section.set_visible(true);
    }

    fn append(self: &Rc<Self>, title: &str, games: Vec<Game>) {
        let first_game_row = self.featured.upgrade().is_none();
        let shelf = Shelf::new(self, title, games);
        if first_game_row {
            shelf.load_visible(self);
        }
        self.shelves.borrow_mut().push(shelf);
    }

    fn load_visible(self: &Rc<Self>) {
        if !self.scroll.is_mapped() {
            return;
        }
        for shelf in self.shelves.borrow().iter() {
            shelf.load_visible(self);
        }
    }

    fn show_favorites(self: &Rc<Self>) {
        self.reset();
        let games = catalog::favorites(self.state.favorite_games());
        if games.is_empty() {
            self.message(tr("Star a game to save it here."));
        } else {
            self.append(tr("Saved games"), games);
        }
    }

    fn home(self: &Rc<Self>) {
        if let Some(time) = self.home_requested.get() {
            if time.elapsed() >= HOME_REFRESH_INTERVAL {
                self.home_requested.set(Some(Instant::now()));
                for shelf in self.shelves.borrow().iter() {
                    shelf.refresh();
                }
            }
            self.load_visible();
            return;
        }
        let request = self.reset();
        self.home_requested.set(Some(Instant::now()));
        let recent = if self.state.skip_server_history() {
            None
        } else {
            Some(catalog::recently_played(
                &self.state.server_history(),
                &self.pc_games.borrow(),
            ))
        };
        let picks = catalog::picks(recent.as_deref().unwrap_or_default());
        if let Some(recent) = recent {
            self.append(tr("Recently Played"), recent);
        }
        if !picks.is_empty() {
            self.append(tr("Discover"), picks);
        }
        if !self.categories.borrow().is_empty() {
            for (title, games) in self.categories.borrow().iter() {
                self.append(title, games.clone());
            }
            if self
                .explored_at
                .get()
                .is_some_and(|time| time.elapsed() < HOME_REFRESH_INTERVAL)
            {
                return;
            }
        }
        catalog::explore(glib::clone!(
            #[weak(rename_to=browser)]
            self,
            move |groups| {
                if browser.generation.get() == request && !groups.is_empty() {
                    if browser.categories.borrow().is_empty() {
                        for (title, games) in &groups {
                            browser.append(title, games.clone());
                        }
                    }
                    browser.categories.replace(groups);
                    browser.explored_at.set(Some(Instant::now()));
                }
            }
        ));
    }

    fn submit(self: &Rc<Self>, entry: &gtk::SearchEntry) {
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
            self.message(tr("Invalid Roblox link"));
            return;
        }
        let request = self.reset();
        self.message(tr("Searching…"));
        let browser = self.clone();
        catalog::search(text.to_owned(), move |answer| {
            if browser.generation.get() != request {
                return;
            }
            match answer {
                Ok(games) if games.is_empty() => browser.message(tr("No games found.")),
                Ok(games) => {
                    browser.section.set_visible(false);
                    browser.layouts.borrow_mut().remove(tr("Search results"));
                    browser.append(tr("Search results"), games)
                }
                Err(_) => browser.message(tr("Roblox didn't answer. Check your connection.")),
            }
        });
    }
}

fn compact(players: u64) -> String {
    match players {
        0..=999 => players.to_string(),
        1000..=999999 => format!("{:.1}K", players as f64 / 1000.),
        _ => format!("{:.1}M", players as f64 / 1000000.),
    }
}
