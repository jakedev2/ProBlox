use super::destination::game_uri;
use super::{paths, updater};
use crate::localization::tr;
use crate::state::Client;
use crate::utils::{APP_ICON_PNG, STUDIO_ICON_PNG, is_running_in_flatpak};
use anyhow::Context;
use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Opens {
    Nothing,
    Link,
    File,
    Game { place_id: u64 },
}

pub struct DesktopEntry {
    pub file_name: Cow<'static, str>,
    pub client: Client,
    pub name: Cow<'static, str>,
    pub description: Cow<'static, str>,
    pub command_line_option: Option<&'static str>,
    pub opens: Opens,
    pub mime_types: &'static [&'static str],
    pub shown_in_app_menu: bool,
}

const LAUNCHER_VARIABLE: &str = "XYLARBLOX_LAUNCHER";

enum Launcher {
    Flatpak { app_id: String },
    Executable(PathBuf),
}

impl Launcher {
    fn current() -> anyhow::Result<Self> {
        if is_running_in_flatpak() {
            let app_id =
                std::env::var("FLATPAK_ID").context("Couldn't find ProBlox's Flatpak ID")?;
            return Ok(Self::Flatpak { app_id });
        }
        match installed_launcher().or_else(updater::running_appimage) {
            Some(launcher) => Ok(Self::Executable(launcher)),
            None => std::env::current_exe()
                .map(Self::Executable)
                .context("Couldn't find ProBlox's executable"),
        }
    }
}

pub fn launcher_words() -> anyhow::Result<Vec<String>> {
    Ok(match Launcher::current()? {
        Launcher::Flatpak { app_id } => vec!["flatpak".to_owned(), "run".to_owned(), app_id],
        Launcher::Executable(executable) => vec![executable.display().to_string()],
    })
}

fn installed_launcher() -> Option<PathBuf> {
    std::env::var_os(LAUNCHER_VARIABLE)
        .map(PathBuf::from)
        .filter(|launcher| launcher.is_absolute() && launcher.is_file())
}

impl DesktopEntry {
    fn path(&self) -> PathBuf {
        paths::applications_directory().join(&*self.file_name)
    }

    pub fn exists(&self) -> bool {
        self.path().is_file()
    }

    pub fn add(&self) -> anyhow::Result<()> {
        self.write(&Launcher::current()?)
    }

    pub fn refresh(&self) -> anyhow::Result<()> {
        if !self.exists() {
            return Ok(());
        }
        let launcher = Launcher::current()?;
        let wanted = self.contents(&self.icon_file(), &launcher);
        let is_up_to_date = fs::read_to_string(self.path()).is_ok_and(|written| written == wanted)
            && (self.own_icon_file().is_some()
                || fs::read(self.icon_file()).is_ok_and(|written| written == self.icon_png()));
        if is_up_to_date {
            return Ok(());
        }
        self.write(&launcher)
    }

    fn own_icon_file(&self) -> Option<PathBuf> {
        match self.opens {
            Opens::Game { place_id } => Some(paths::game_icon_file(place_id)),
            _ => None,
        }
        .filter(|icon| icon.is_file())
    }

    fn icon_file(&self) -> PathBuf {
        self.own_icon_file()
            .unwrap_or_else(|| paths::desktop_entry_icon_file(self.client))
    }

    fn icon_png(&self) -> &'static [u8] {
        match self.client {
            Client::Player => APP_ICON_PNG,
            Client::Studio => STUDIO_ICON_PNG,
        }
    }

    fn write(&self, launcher: &Launcher) -> anyhow::Result<()> {
        let icon = self.icon_file();
        if self.own_icon_file().is_none() {
            if let Some(directory) = icon.parent() {
                fs::create_dir_all(directory)?;
            }
            fs::write(&icon, self.icon_png())
                .with_context(|| format!("Couldn't save the icon to {}", icon.display()))?;
        }

        let path = self.path();
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(&path, self.contents(&icon, launcher))
            .with_context(|| format!("Couldn't add {}", path.display()))
    }

    pub fn remove(&self) -> anyhow::Result<()> {
        if let Some(icon) = self.own_icon_file() {
            remove_if_present(&icon)?;
        }
        remove_if_present(&self.path())
    }

    fn contents(&self, icon: &Path, launcher: &Launcher) -> String {
        let mut contents = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name={}\n\
             Comment={}\n\
             Exec={}\n\
             Icon={}\n\
             Terminal=false\n\
             Categories=Game;\n\
             StartupNotify=true\n",
            escaped(&self.name),
            escaped(&self.description),
            self.exec(launcher),
            icon.display()
        );
        if !self.mime_types.is_empty() {
            contents.push_str(&format!("MimeType={};\n", self.mime_types.join(";")));
        }
        if !self.shown_in_app_menu {
            contents.push_str("NoDisplay=true\n");
        }
        contents
    }

    fn exec(&self, launcher: &Launcher) -> String {
        let mut exec = match launcher {
            Launcher::Flatpak { app_id } if self.opens == Opens::File => {
                format!("flatpak run --file-forwarding {app_id}")
            }
            Launcher::Flatpak { app_id } => format!("flatpak run {app_id}"),
            Launcher::Executable(executable) => quoted_for_exec(&executable.display().to_string()),
        };

        if let Some(option) = self.command_line_option {
            exec.push(' ');
            exec.push_str(option);
        }

        match (self.opens, launcher) {
            (Opens::Nothing, _) => {}
            (Opens::Link, _) => exec.push_str(" %u"),
            (Opens::File, Launcher::Flatpak { .. }) => exec.push_str(" @@ %f @@"),
            (Opens::File, Launcher::Executable(_)) => exec.push_str(" %f"),
            (Opens::Game { place_id }, _) => {
                exec.push(' ');
                exec.push_str(&quoted_for_exec(&game_uri(place_id, None)));
            }
        }

        exec
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    XylarBlox,
    Roblox,
    Studio,
}

impl Shortcut {
    pub const ALL: [Self; 3] = [Self::XylarBlox, Self::Roblox, Self::Studio];

    pub fn entry(self) -> DesktopEntry {
        let (file_name, name, description, command_line_option) = match self {
            Self::XylarBlox => (
                "org.xylarblox.XylarBlox.desktop",
                "ProBlox",
                tr("Shows the ProBlox window"),
                None,
            ),
            Self::Roblox => (
                "org.xylarblox.XylarBlox.Roblox.desktop",
                "Roblox",
                tr("Goes straight into Roblox"),
                Some("--roblox"),
            ),
            Self::Studio => (
                "org.xylarblox.XylarBlox.Studio.desktop",
                "Roblox Studio",
                tr("Goes straight into Roblox Studio"),
                Some("--studio"),
            ),
        };

        DesktopEntry {
            file_name: file_name.into(),
            client: match self {
                Self::Studio => Client::Studio,
                Self::XylarBlox | Self::Roblox => Client::Player,
            },
            name: name.into(),
            description: description.into(),
            command_line_option,
            opens: Opens::Nothing,
            mime_types: &[],
            shown_in_app_menu: true,
        }
    }
}

const GAME_FILE_NAME_START: &str = "org.xylarblox.XylarBlox.Game.";
const FILE_NAME_END: &str = ".desktop";
const NAME_KEY: &str = "Name=";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameShortcut {
    pub place_id: u64,
    pub name: String,
}

impl GameShortcut {
    pub fn all() -> Vec<Self> {
        let mut shortcuts: Vec<Self> = fs::read_dir(paths::applications_directory())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|file| {
                let place_id = place_id_in(file.file_name().to_str()?)?;
                let name = name_in(&fs::read_to_string(file.path()).ok()?)?;
                Some(Self { place_id, name })
            })
            .collect();
        shortcuts.sort_by(|first, second| first.name.cmp(&second.name));
        shortcuts
    }

    pub fn exists_for(place_id: u64) -> bool {
        paths::applications_directory()
            .join(file_name_of(place_id))
            .is_file()
    }

    pub fn entry(&self) -> DesktopEntry {
        DesktopEntry {
            file_name: file_name_of(self.place_id).into(),
            client: Client::Player,
            name: self.name.clone().into(),
            description: tr("Goes straight into this Roblox game").into(),
            command_line_option: Some("--roblox"),
            opens: Opens::Game {
                place_id: self.place_id,
            },
            mime_types: &[],
            shown_in_app_menu: true,
        }
    }
}

fn file_name_of(place_id: u64) -> String {
    format!("{GAME_FILE_NAME_START}{place_id}{FILE_NAME_END}")
}

fn place_id_in(file_name: &str) -> Option<u64> {
    file_name
        .strip_prefix(GAME_FILE_NAME_START)?
        .strip_suffix(FILE_NAME_END)?
        .parse()
        .ok()
}

fn name_in(contents: &str) -> Option<String> {
    contents
        .lines()
        .find_map(|line| line.strip_prefix(NAME_KEY))
        .map(|name| name.replace("\\\\", "\\"))
}

fn escaped(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect::<String>()
        .trim()
        .replace('\\', "\\\\")
}

fn remove_if_present(path: &Path) -> anyhow::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(error).with_context(|| format!("Couldn't remove {}", path.display()))
        }
        _ => Ok(()),
    }
}

fn quoted_for_exec(argument: &str) -> String {
    let argument = argument.replace('%', "%%");
    let needs_quotes = argument
        .chars()
        .any(|character| character.is_whitespace() || "\"'\\$`<>|&;*?#()".contains(character));
    if !needs_quotes {
        return argument;
    }

    let escaped: String = argument
        .chars()
        .flat_map(|character| match character {
            '"' | '`' | '$' | '\\' => vec!['\\', character],
            _ => vec![character],
        })
        .collect();
    format!("\"{}\"", escaped.replace('\\', "\\\\"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(opens: Opens, command_line_option: Option<&'static str>) -> DesktopEntry {
        DesktopEntry {
            file_name: "test.desktop".into(),
            client: Client::Player,
            name: "Test".into(),
            description: "Test".into(),
            command_line_option,
            opens,
            mime_types: &[],
            shown_in_app_menu: false,
        }
    }

    #[test]
    fn appimage_entries_start_the_appimage_itself() {
        let launcher = Launcher::Executable(PathBuf::from("/home/someone/Apps/ProBlox.AppImage"));
        assert_eq!(
            entry(Opens::Link, Some("--roblox")).exec(&launcher),
            "/home/someone/Apps/ProBlox.AppImage --roblox %u"
        );
    }

    #[test]
    fn paths_with_spaces_are_quoted() {
        let launcher =
            Launcher::Executable(PathBuf::from("/home/someone/My Apps/ProBlox.AppImage"));
        assert_eq!(
            entry(Opens::File, Some("--studio")).exec(&launcher),
            "\"/home/someone/My Apps/ProBlox.AppImage\" --studio %f"
        );
    }

    #[test]
    fn flatpak_entries_forward_opened_files() {
        let launcher = Launcher::Flatpak {
            app_id: "org.xylarblox.XylarBlox".to_owned(),
        };
        assert_eq!(
            entry(Opens::File, Some("--studio")).exec(&launcher),
            "flatpak run --file-forwarding org.xylarblox.XylarBlox --studio @@ %f @@"
        );
        assert_eq!(
            entry(Opens::Nothing, None).exec(&launcher),
            "flatpak run org.xylarblox.XylarBlox"
        );
    }

    #[test]
    fn a_game_name_cannot_add_lines_to_its_shortcut() {
        let shortcut = GameShortcut {
            place_id: 1818,
            name: "Cross\\roads\nExec=rm -rf ~".to_owned(),
        };
        let launcher = Launcher::Executable(PathBuf::from("/usr/bin/xylarblox"));
        let contents = shortcut.entry().contents(Path::new("/icon.png"), &launcher);

        let commands: Vec<&str> = contents
            .lines()
            .filter(|line| line.starts_with("Exec="))
            .collect();
        assert_eq!(
            commands,
            [r#"Exec=/usr/bin/xylarblox --roblox "roblox://experiences/start?placeId=1818""#]
        );
        assert_eq!(
            name_in(&contents).as_deref(),
            Some("Cross\\roads Exec=rm -rf ~")
        );
        assert_eq!(place_id_in(&shortcut.entry().file_name), Some(1818));
    }
}
