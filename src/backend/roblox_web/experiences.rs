use super::request::{escaped, get};
use super::thumbnails::{self, Thumbnail};
use serde::Deserialize;

const MOST_SHOWN_IN_A_SORT: usize = 18;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Experience {
    pub place_id: u64,
    pub name: String,
    pub player_count: Option<u64>,
    pub icon_url: String,
}

pub struct Sort {
    pub title: String,
    pub experiences: Vec<Experience>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Game {
    pub universe_id: u64,
    pub root_place_id: u64,
    pub name: String,
    #[serde(default)]
    pub player_count: Option<u64>,
}

#[derive(Deserialize)]
struct Sorts {
    sorts: Vec<ListedSort>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ListedSort {
    #[serde(default)]
    pub sort_display_name: String,
    #[serde(default)]
    pub games: Vec<Game>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchResults {
    search_results: Vec<ResultGroup>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResultGroup {
    content_group_type: String,
    contents: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Universe {
    universe_id: Option<u64>,
}

pub(super) fn explore() -> anyhow::Result<Vec<ListedSort>> {
    let page: Sorts = get(
        None,
        "apis",
        &format!(
            "explore-api/v1/get-sorts?sessionId={}&device=computer&country=all",
            gtk::glib::uuid_string_random()
        ),
    )?;
    Ok(page
        .sorts
        .into_iter()
        .filter(|sort| !sort.games.is_empty())
        .map(|mut sort| {
            sort.games.truncate(MOST_SHOWN_IN_A_SORT);
            sort
        })
        .collect())
}

pub fn popular() -> anyhow::Result<Vec<Sort>> {
    Ok(explore()?
        .into_iter()
        .map(|sort| Sort {
            title: sort.sort_display_name,
            experiences: with_icons(sort.games),
        })
        .collect())
}

pub fn search(text: &str) -> anyhow::Result<Vec<Experience>> {
    Ok(with_icons(search_games(text)?))
}

pub(super) fn search_games(text: &str) -> anyhow::Result<Vec<Game>> {
    let results: SearchResults = get(
        None,
        "apis",
        &format!(
            "search-api/omni-search?searchQuery={}&pageToken=&sessionId={}&pageType=all",
            escaped(text),
            gtk::glib::uuid_string_random()
        ),
    )?;
    let games = results
        .search_results
        .into_iter()
        .filter(|group| group.content_group_type == "Game")
        .flat_map(|group| group.contents)
        .filter_map(|game| serde_json::from_value(game).ok())
        .collect();
    Ok(games)
}

pub fn icons_of_places(place_ids: &[u64]) -> anyhow::Result<Vec<(u64, String)>> {
    let universes: Vec<(u64, u64)> = place_ids
        .iter()
        .filter_map(|place_id| {
            let universe: Universe = get(
                None,
                "apis",
                &format!("universes/v1/places/{place_id}/universe"),
            )
            .ok()?;
            Some((*place_id, universe.universe_id?))
        })
        .collect();
    let ids: Vec<u64> = universes.iter().map(|(_, universe)| *universe).collect();
    let icons = thumbnails::urls(Thumbnail::GameIcon, &ids);
    Ok(universes
        .into_iter()
        .filter_map(|(place_id, universe)| Some((place_id, icons.get(&universe)?.clone())))
        .collect())
}

fn with_icons(games: Vec<Game>) -> Vec<Experience> {
    let ids: Vec<u64> = games.iter().map(|game| game.universe_id).collect();
    let mut icons = thumbnails::urls(Thumbnail::GameIcon, &ids);
    games
        .into_iter()
        .map(|game| Experience {
            place_id: game.root_place_id,
            name: game.name,
            player_count: game.player_count,
            icon_url: icons.remove(&game.universe_id).unwrap_or_default(),
        })
        .collect()
}
