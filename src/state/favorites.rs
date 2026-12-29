use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Favorite {
    pub place: u64,
    pub title: String,
    pub universe: Option<u64>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, glib::Boxed, Serialize, Deserialize)]
#[boxed_type(name = "ProBloxFavoriteGames")]
#[serde(transparent)]
pub struct FavoriteGames(pub Vec<Favorite>);

impl FavoriteGames {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[cfg(any(windows, test))]
    pub fn contains(&self, place: u64) -> bool {
        self.0.iter().any(|game| game.place == place)
    }

    #[cfg(any(windows, test))]
    pub fn toggle(mut self, game: Favorite) -> Self {
        if self.contains(game.place) {
            self.0.retain(|g| g.place != game.place);
        } else if game.place != 0 {
            self.0.insert(0, game);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorites_persist_newest_first_and_toggle_by_place() {
        let game = |place| Favorite {
            place,
            title: format!("Favorite {place}"),
            universe: Some(place + 10),
        };
        let favorites = FavoriteGames::default()
            .toggle(game(0))
            .toggle(game(1))
            .toggle(game(2));
        let restored: FavoriteGames =
            serde_json::from_str(&serde_json::to_string(&favorites).unwrap()).unwrap();
        assert_eq!(restored.0, vec![game(2), game(1)]);
        assert_eq!(
            restored
                .toggle(Favorite {
                    title: "Renamed".into(),
                    ..game(2)
                })
                .0,
            vec![game(1)]
        );
    }
}
