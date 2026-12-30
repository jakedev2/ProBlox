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

pub fn recently_played(history: &crate::state::ServerHistory) -> Vec<Game> {
    let mut seen = HashSet::new();
    history
        .0
        .iter()
        .filter(|game| {
            game.place_id != 0 && game.last_played_at().is_some() && seen.insert(game.place_id)
        })
        .map(|game| Game {
            place: game.place_id,
            title: game.title(),
            creator: String::new(),
            players: None,
            art: None,
            recent: true,
            universe: PICKS.iter().find(|p| p.0 == game.place_id).map(|p| p.1),
        })
        .collect()
}

pub fn picks(recent: &[Game]) -> Vec<Game> {
    PICKS
        .into_iter()
        .filter(|(place, _, _)| !recent.iter().any(|g| g.place == *place))
        .map(|(place, universe, title)| Game {
            place,
            title: title.to_owned(),
            creator: String::new(),
            players: None,
            art: None,
            recent: false,
            universe: Some(universe),
        })
        .collect()
}

fn cards(games: Vec<experiences::Game>) -> Vec<Game> {
    let mut seen = HashSet::new();
    games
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
        .collect()
}

pub fn explore(done: impl FnOnce(Vec<(String, Vec<Game>)>) + 'static) {
    run_quietly(
        || {
            Ok(experiences::explore()?
                .into_iter()
                .map(|sort| (sort.sort_display_name, cards(sort.games)))
                .filter(|(title, games)| !title.trim().is_empty() && !games.is_empty())
                .take(8)
                .collect())
        },
        move |result| done(result.unwrap_or_default()),
    );
}

pub fn search(text: String, done: impl FnOnce(anyhow::Result<Vec<Game>>) + 'static) {
    run_quietly(move || experiences::search_games(&text).map(cards), done);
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
    use crate::state::{JoinedServer, ServerHistory};

    #[test]
    fn recent_games_follow_joins_and_exclude_forgotten_pins() {
        let join = |joined_at: i64| JoinedServer {
            job_id: joined_at.to_string(),
            address: None,
            location: None,
            joined_at,
        };
        let mut history = ServerHistory::default()
            .with_join(606849621, join(1))
            .with_pinned(606849621, true);
        for place in 0..=8 {
            history = history.with_join(place, join(place as i64 + 2));
        }
        history = history.with_join(3, join(12));
        let recent = recently_played(&history);
        assert_eq!(
            recent.iter().map(|g| g.place).collect::<Vec<_>>(),
            [3, 8, 7, 6, 5, 4, 2, 1, 606849621]
        );
        assert_eq!(recent.last().unwrap().universe, Some(245662005));
        assert!(!picks(&recent).iter().any(|g| g.place == 606849621));
        assert!(recently_played(&history.with_only_pins()).is_empty());
    }

    #[test]
    fn catalog_rows_ignore_invalid_and_duplicate_places() {
        let games = [0, 1, 1, 2]
            .into_iter()
            .map(|id| experiences::Game {
                root_place_id: id,
                universe_id: id,
                name: id.to_string(),
                player_count: None,
            })
            .collect();
        assert_eq!(
            cards(games).iter().map(|g| g.place).collect::<Vec<_>>(),
            [1, 2]
        );
    }
}
