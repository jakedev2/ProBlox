use crate::state::{AppState, CursorStyle};
use std::path::PathBuf;

pub struct ModSettings {
    pub old_character_sounds: bool,
    pub cursor_style: CursorStyle,
    pub custom_cursor: PathBuf,
    #[cfg(windows)]
    pub sky: String,
    #[cfg(windows)]
    pub wheel: String,
    #[cfg(windows)]
    pub floating_cursor: String,
    pub custom_font: PathBuf,
    pub custom_mods: bool,
}

impl ModSettings {
    pub fn of(state: &AppState) -> Self {
        Self {
            old_character_sounds: state.old_character_sounds(),
            cursor_style: state.cursor_style(),
            custom_cursor: state.custom_cursor().into(),
            #[cfg(windows)]
            sky: state.sky_preset(),
            #[cfg(windows)]
            wheel: state.wheel_preset(),
            #[cfg(windows)]
            floating_cursor: state.floating_cursor(),
            custom_font: state.custom_font().into(),
            custom_mods: state.custom_mods(),
        }
    }
}
