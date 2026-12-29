#[path = "../roblox_web/experiences.rs"]
mod experiences;
#[path = "../roblox_web/images.rs"]
pub mod images;
#[path = "../roblox_web/request.rs"]
mod request;
#[path = "../roblox_web/session.rs"]
mod session;
#[path = "../roblox_web/thumbnails.rs"]
mod thumbnails;

use self::session::Session;
use super::background::run_quietly;
use serde::Deserialize;
use std::collections::HashSet;

const PICKS: [(u64, u64, &str); 7] = [
    (2753915549, 994732206, "Blox Fruits"),
    (606849621, 245662005, "Jailbreak"),
    (189707, 65241, "Natural Disaster Survival"),
    (4924922222, 1686885941, "Brookhaven RP"),
    (920587237, 383310974, "Adopt Me!"),
    (142823291, 66654135, "Murder Mystery 2"),
    (6516141723, 2440500124, "DOORS"),
];

#[derive(Clone)]
pub struct Game {
    pub place: u64,
    pub title: String,
    pub creator: String,
    pub players: Option<u64>,
    pub art: Option<String>,
    pub recent: bool,
    pub universe: Option<u64>,
}

pub fn favorites(saved: crate::state::FavoriteGames) -> Vec<Game> {
    saved
        .0
        .into_iter()
        .map(|favorite| Game {
            place: favorite.place,
            title: favorite.title,
            universe: favorite.universe,
            creator: String::new(),
            players: None,
            art: None,
            recent: false,
        })
        .collect()
}

pub fn home(recent: Vec<(u64, String)>) -> Vec<Game> {
    let mut games = Vec::new();
    let mut seen = HashSet::new();
    for (place, title) in recent.into_iter().take(6) {
        if place != 0 && seen.insert(place) {
            games.push(Game {
                place,
                title,
                creator: String::new(),
                players: None,
                art: None,
                recent: true,
                universe: PICKS.iter().find(|p| p.0 == place).map(|p| p.1),
            });
        }
    }
    for (place, universe, title) in PICKS {
        if seen.insert(place) {
            games.push(Game {
                place,
                title: title.to_owned(),
                creator: String::new(),
                players: None,
                art: None,
                recent: false,
                universe: Some(universe),
            });
        }
    }
    games
}

pub fn search(text: String, done: impl FnOnce(anyhow::Result<Vec<Game>>) + 'static) {
    run_quietly(
        move || {
            let mut seen = HashSet::new();
            Ok(experiences::search_games(&text)?
                .into_iter()
                .filter(|g| g.root_place_id > 0 && seen.insert(g.root_place_id))
                .take(18)
                .map(|g| Game {
                    place: g.root_place_id,
                    title: g.name,
                    creator: String::new(),
                    players: g.player_count,
                    art: None,
                    recent: false,
                    universe: Some(g.universe_id),
                })
                .collect())
        },
        done,
    );
}

#[derive(Deserialize)]
struct Listing<T> {
    data: Vec<T>,
}
#[derive(Deserialize)]
struct Details {
    id: u64,
    creator: Creator,
    playing: u64,
}
#[derive(Deserialize)]
struct Creator {
    name: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Gallery {
    universe_id: u64,
    thumbnails: Option<Vec<Image>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Image {
    state: String,
    image_url: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Universe {
    universe_id: Option<u64>,
}

pub fn details(mut games: Vec<Game>, done: impl FnOnce(Vec<Game>) + 'static) {
    run_quietly(
        move || {
            for game in &mut games {
                if game.universe.is_none() {
                    game.universe = request::get::<Universe>(
                        None,
                        "apis",
                        &format!("universes/v1/places/{}/universe", game.place),
                    )
                    .ok()
                    .and_then(|u| u.universe_id);
                }
            }
            for batch in games.chunks_mut(20) {
                let ids = batch
                    .iter()
                    .filter_map(|game| game.universe.map(|id| id.to_string()))
                    .collect::<Vec<_>>()
                    .join(",");
                if !ids.is_empty() {
                    if let Ok(listing) = request::get::<Listing<Gallery>>(
                        None,
                        "thumbnails",
                        &format!(
                            "v1/games/multiget/thumbnails?universeIds={ids}&countPerUniverse=1&defaults=true&size=768x432&format=Png&isCircular=false"
                        ),
                    ) {
                        for game in batch.iter_mut() {
                            game.art = listing
                                .data
                                .iter()
                                .find(|item| Some(item.universe_id) == game.universe)
                                .and_then(|item| item.thumbnails.as_ref())
                                .and_then(|list| list.iter().find(|i| i.state == "Completed"))
                                .and_then(|i| i.image_url.clone());
                        }
                    }
                    if let Ok(listing) = request::get::<Listing<Details>>(
                        None,
                        "games",
                        &format!("v1/games?universeIds={ids}"),
                    ) {
                        for game in batch.iter_mut() {
                            if let Some(details) = listing
                                .data
                                .iter()
                                .find(|item| Some(item.id) == game.universe)
                            {
                                game.players = Some(details.playing);
                                game.creator.clone_from(&details.creator.name);
                            }
                        }
                    }
                }
            }
            Ok(games)
        },
        move |result| {
            if let Ok(games) = result {
                done(games)
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_comes_first_without_duplicate_cards_or_invalid_places() {
        let games = home(vec![
            (0, "".into()),
            (606849621, "Jailbreak".into()),
            (123, "Mine".into()),
        ]);
        assert_eq!(games[0].place, 606849621);
        assert_eq!(games[0].universe, Some(245662005));
        assert_eq!(games[1].place, 123);
        assert_eq!(games.iter().filter(|game| game.recent).count(), 2);
        assert_eq!(games.len(), PICKS.len() + 1);
        assert_eq!(home(vec![])[0].place, 2753915549);
    }
}
