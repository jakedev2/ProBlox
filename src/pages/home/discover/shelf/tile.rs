use super::super::{Browser, Game, catalog, compact, label, picture, star_icon, update_star};
use crate::backend;
use crate::localization::{tr, tr_format};
use crate::state::Favorite;
use gtk::{Align, Orientation, glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

pub(super) struct Tile {
    pub widget: gtk::Overlay,
    pub frame: gtk::Overlay,
    pub game: RefCell<Game>,
    pub star: gtk::Button,
    pub requested: Cell<bool>,
    image: gtk::Picture,
    name: gtk::Label,
    playing: gtk::Label,
}

impl Tile {
    pub fn new(browser: &Rc<Browser>, game: Game, index: usize) -> Rc<Self> {
        let content = gtk::Box::new(Orientation::Vertical, 3);
        let image = picture();
        let cached = browser
            .covers
            .borrow()
            .iter()
            .find(|(g, _)| g.place == game.place)
            .cloned();
        let mut game = game;
        if let Some((old, texture)) = cached {
            image.set_paintable(Some(&texture));
            game.art = old.art;
            game.creator = old.creator;
            game.players = game.players.or(old.players);
            game.universe = game.universe.or(old.universe);
            if game.recent {
                game.title = old.title;
            }
        }
        let card = gtk::Button::builder()
            .css_classes(["game-card", "flat"])
            .tooltip_text(&game.title)
            .build();
        let frame = gtk::Overlay::builder()
            .overflow(gtk::Overflow::Hidden)
            .css_classes(["game-art", &format!("cover-{}", index % 5)])
            .build();
        let fallback = gtk::Label::builder()
            .label(game.title.chars().next().unwrap_or('?').to_string())
            .css_classes(["game-initial"])
            .build();
        frame.set_child(Some(&fallback));
        frame.add_overlay(&image);
        let cover = crate::components::catalog_layer::wrap(&frame);
        cover.add_css_class("cover-layer");
        content.append(&cover);
        let name = label("game-name");
        name.set_max_width_chars(1);
        name.set_text(&game.title);
        content.append(&name);
        let playing = label("game-count");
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

        tile.add_overlay(&star);
        update_star(&star, browser.state.favorite_games().contains(place));
        let tile = Rc::new(Self {
            widget: tile,
            frame,
            game: RefCell::new(game),
            star,
            image,
            name,
            playing,
            requested: Cell::new(false),
        });
        tile.count();
        tile.star.connect_clicked(glib::clone!(
            #[weak]
            browser,
            #[weak]
            tile,
            move |_| {
                let item = {
                    let game = tile.game.borrow();
                    Favorite {
                        place,
                        title: game.title.clone(),
                        universe: game.universe,
                    }
                };
                browser
                    .state
                    .set_favorite_games(browser.state.favorite_games().toggle(item));
            }
        ));
        card.connect_clicked(glib::clone!(
            #[weak]
            browser,
            move |_| backend::join_game(&browser.state, place)
        ));
        let preview = glib::clone!(
            #[weak]
            browser,
            #[weak]
            tile,
            move || tile.preview(&browser)
        );
        let motion = gtk::EventControllerMotion::new();
        motion.connect_motion(glib::clone!(
            #[weak]
            browser,
            #[weak]
            tile,
            move |_, _, _| {
                if !tile.widget.has_css_class("featured")
                    && browser
                        .last_scroll
                        .get()
                        .is_none_or(|time| time.elapsed() > Duration::from_millis(95))
                {
                    tile.preview(&browser);
                }
            }
        ));
        tile.widget.add_controller(motion);
        let focus = gtk::EventControllerFocus::new();
        focus.connect_enter(move |_| preview());
        tile.widget.add_controller(focus);
        tile
    }

    pub fn place(&self) -> u64 {
        self.game.borrow().place
    }

    fn count(&self) {
        let game = self.game.borrow();
        self.playing.set_text(&game.players.map_or_else(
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
    }

    pub fn preview(&self, browser: &Browser) {
        let game = self.game.borrow();
        browser.selected.set(game.place);
        browser.universe.set(game.universe);
        update_star(
            &browser.favorite,
            browser.state.favorite_games().contains(game.place),
        );
        browser.title.set_text(&game.title);
        browser.author.set_text(&if game.creator.is_empty() {
            String::from("Roblox")
        } else {
            tr_format!("by {creator}", creator = game.creator)
        });
        if let Some(art) = self.image.paintable() {
            browser.hero.set_paintable(Some(&art));
        }
        if let Some(previous) = browser.featured.upgrade() {
            previous.remove_css_class("featured");
        }
        browser.featured.set(Some(&self.widget));
        self.widget.add_css_class("featured");
    }

    pub fn update(self: &Rc<Self>, browser: &Rc<Browser>, game: Game) {
        let url = game.art.clone();
        let unchanged = self.image.paintable().is_some() && self.game.borrow().art == url;
        if self.name.text() != game.title {
            self.name.set_text(&game.title);
            if let Some(card) = self.widget.child() {
                card.set_tooltip_text(Some(&game.title));
            }
        }
        self.game.replace(game);
        self.count();
        if self.widget.has_css_class("featured") {
            self.preview(browser);
        }
        if !unchanged && let Some(url) = url {
            catalog::images::show(
                &url,
                glib::clone!(
                    #[weak]
                    browser,
                    #[weak(rename_to=tile)]
                    self,
                    move |texture| {
                        let mut covers = browser.covers.borrow_mut();
                        covers.retain(|(g, _)| g.place != tile.place());
                        covers.push_front((tile.game.borrow().clone(), texture.clone()));
                        covers.truncate(48);
                        drop(covers);
                        tile.image.set_paintable(Some(texture));
                        if tile.widget.has_css_class("featured") {
                            browser.hero.set_paintable(Some(texture));
                        }
                    }
                ),
            );
        }
    }
}
