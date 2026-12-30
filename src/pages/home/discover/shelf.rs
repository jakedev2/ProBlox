use super::{Browser, Game, catalog, tr, update_star};
use crate::state::FavoriteGames;
use gtk::{Orientation, glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

mod tile;
use tile::Tile;

#[derive(Clone, Copy, Default)]
pub(super) struct Layout {
    collapsed: bool,
    expanded: bool,
}

pub(super) struct Shelf {
    title: String,
    games: Vec<Game>,
    grid: gtk::Grid,
    toggle: gtk::ToggleButton,
    more: gtk::ToggleButton,
    arrow: gtk::Image,
    columns: Cell<usize>,
    tiles: RefCell<Vec<Rc<Tile>>>,
    shown: Cell<usize>,
}

impl Shelf {
    pub fn new(browser: &Rc<Browser>, title: &str, games: Vec<Game>) -> Rc<Self> {
        let layout = browser
            .layouts
            .borrow()
            .get(title)
            .copied()
            .unwrap_or_default();
        let block = gtk::Box::new(Orientation::Vertical, 9);
        let header = gtk::Box::new(Orientation::Horizontal, 8);
        let caption = gtk::Box::new(Orientation::Horizontal, 9);
        let arrow = gtk::Image::new();
        caption.append(&arrow);
        let name = super::label("game-section");
        name.set_text(title);
        caption.append(&name);
        let count = gtk::Label::new(Some(&games.len().to_string()));
        count.add_css_class("shelf-count");
        caption.append(&count);
        let toggle = gtk::ToggleButton::builder()
            .child(&caption)
            .active(!layout.collapsed)
            .css_classes(["flat", "shelf-toggle"])
            .build();
        let more = gtk::ToggleButton::builder()
            .active(layout.expanded)
            .hexpand(true)
            .halign(gtk::Align::End)
            .css_classes(["flat", "shelf-more"])
            .build();
        header.append(&toggle);
        if browser.home_requested.get().is_some()
            && browser.shelves.borrow().is_empty()
            && !browser.state.skip_server_history()
        {
            header.append(&browser.pc_button());
        }
        header.append(&more);
        block.append(&header);
        let grid = gtk::Grid::builder()
            .column_homogeneous(true)
            .column_spacing(14)
            .row_spacing(18)
            .build();
        if games.is_empty() {
            let empty = super::label("shelf-empty");
            empty.set_text(tr("Play a game through ProBlox to see it here."));
            grid.attach(&empty, 0, 0, 1, 1);
        }
        block.append(&grid);
        browser.sections.append(&block);
        let shelf = Rc::new(Self {
            title: title.to_owned(),
            games,
            grid,
            toggle,
            more,
            arrow,
            columns: Cell::new(0),
            tiles: RefCell::default(),
            shown: Cell::new(0),
        });
        for button in [&shelf.toggle, &shelf.more] {
            button.connect_toggled(glib::clone!(
                #[weak]
                shelf,
                #[weak]
                browser,
                move |_| {
                    browser.layouts.borrow_mut().insert(
                        shelf.title.clone(),
                        Layout {
                            collapsed: !shelf.toggle.is_active(),
                            expanded: shelf.more.is_active(),
                        },
                    );
                    shelf.layout(&browser);
                    shelf.load_visible(&browser);
                }
            ));
        }
        shelf.layout(browser);
        shelf
    }

    pub fn layout(&self, browser: &Rc<Browser>) {
        let open = self.toggle.is_active();
        let all = self.more.is_active();
        let width = browser.scroll.width() - browser.feed.margin_end();
        let width = if width > 0 { width } else { 984 };
        let cols = ((width + 14) / 182).clamp(2, 10) as usize;
        let art_height = ((width + 14) / cols as i32 - 18) * 9 / 16;
        self.arrow.set_icon_name(Some(if open {
            "go-down-symbolic"
        } else {
            "go-next-symbolic"
        }));
        self.toggle.set_tooltip_text(Some(if open {
            tr("Collapse section")
        } else {
            tr("Expand section")
        }));
        self.grid.set_visible(open);
        self.more.set_visible(open && self.games.len() > cols);
        self.more
            .set_label(if all { tr("Show less") } else { tr("Show all") });
        if self.games.is_empty() {
            return;
        }
        let shown = if all {
            self.games.len()
        } else {
            self.games.len().min(cols)
        };
        if shown == self.shown.get() && cols == self.columns.get() {
            for tile in self.tiles.borrow().iter() {
                tile.frame.set_height_request(art_height);
            }
            return;
        }
        self.shown.set(shown);
        self.columns.set(cols);
        while let Some(child) = self.grid.first_child() {
            self.grid.remove(&child);
        }
        let mut tiles = self.tiles.borrow_mut();
        for index in 0..shown {
            if tiles.len() == index {
                let tile = Tile::new(browser, self.games[index].clone(), index);
                if index == 0 && browser.featured.upgrade().is_none() {
                    tile.preview(browser);
                }
                tiles.push(tile);
            }
            tiles[index].frame.set_height_request(art_height);
            self.grid.attach(
                &tiles[index].widget,
                (index % cols) as i32,
                (index / cols) as i32,
                1,
                1,
            );
        }
        if shown < cols {
            self.grid.attach(
                &gtk::Box::new(Orientation::Horizontal, 0),
                shown as i32,
                0,
                (cols - shown) as i32,
                1,
            );
        }
    }

    pub fn sync_stars(&self, saved: &FavoriteGames) {
        for tile in self.tiles.borrow().iter() {
            update_star(&tile.star, saved.contains(tile.place()));
        }
    }

    pub fn refresh(&self) {
        for tile in self.tiles.borrow().iter() {
            tile.requested.set(false);
        }
    }

    pub fn load_visible(&self, browser: &Rc<Browser>) {
        let tiles = self.tiles.borrow();
        if tiles.is_empty() {
            return;
        }
        let mut pending = Vec::new();
        let height = browser.scroll.height() as f32;
        let offset = browser.scroll.vadjustment().value() as f32;
        for row in tiles[..self.shown.get()].chunks(self.columns.get()) {
            if row.iter().all(|tile| tile.requested.get()) {
                continue;
            }
            let first = &row[0].widget;
            let near = self.grid.is_visible()
                && (first.has_css_class("featured")
                    || (first.is_mapped()
                        && first.compute_bounds(&browser.feed).is_some_and(|rect| {
                            rect.y() < offset + height + 250.
                                && rect.y() + rect.height() > offset - 200.
                        })));
            for tile in row {
                if !tile.requested.get() && (near || tile.widget.has_css_class("featured")) {
                    tile.requested.set(true);
                    pending.push(tile.clone());
                }
            }
        }
        if pending.is_empty() {
            return;
        }
        let games = pending
            .iter()
            .map(|tile| tile.game.borrow().clone())
            .collect();
        let targets = pending.iter().map(Rc::downgrade).collect::<Vec<_>>();
        catalog::details(
            games,
            glib::clone!(
                #[weak]
                browser,
                move |games| {
                    for (target, game) in targets.into_iter().zip(games) {
                        if let Some(tile) = target.upgrade() {
                            tile.update(&browser, game);
                        }
                    }
                }
            ),
        );
    }
}
