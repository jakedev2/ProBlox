use super::registry::{self, HKEY_CURRENT_USER};
use super::{installations, roblox};
use crate::localization::tr;
use crate::state::Client;
use anyhow::Context;
use std::path::Path;

const PREVIOUS_COMMAND: &str = "BeforeXylarBlox";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Handler {
    RobloxLinks,
    StudioLinks,
}

impl Handler {
    pub const ALL: [Self; 2] = [Self::RobloxLinks, Self::StudioLinks];

    pub fn title(self) -> &'static str {
        match self {
            Self::RobloxLinks => tr("Handle Roblox links"),
            Self::StudioLinks => tr("Handle Roblox Studio links"),
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::RobloxLinks => {
                tr("The Play button on roblox.com then uses your mods and settings")
            }
            Self::StudioLinks => tr("Edit in Studio and Studio sign-in"),
        }
    }

    fn client(self) -> Client {
        match self {
            Self::RobloxLinks => Client::Player,
            Self::StudioLinks => Client::Studio,
        }
    }

    fn schemes(self) -> [&'static str; 2] {
        match self {
            Self::RobloxLinks => ["roblox", "roblox-player"],
            Self::StudioLinks => ["roblox-studio", "roblox-studio-auth"],
        }
    }

    fn command(self, launcher: &Path) -> String {
        let option = match self {
            Self::RobloxLinks => "--roblox",
            Self::StudioLinks => "--studio",
        };
        format!("\"{}\" {option} \"%1\"", launcher.display())
    }
}

pub fn command_key(scheme: &str) -> String {
    format!(r"Software\Classes\{scheme}\shell\open\command")
}

pub fn is_enabled(handler: Handler) -> bool {
    let Ok(launcher) = std::env::current_exe() else {
        return false;
    };
    let command = handler.command(&launcher);
    handler
        .schemes()
        .iter()
        .all(|scheme| current_command(scheme, "").as_deref() == Some(&command))
}

pub fn set_enabled(handler: Handler, enabled: bool) -> anyhow::Result<()> {
    let launcher = std::env::current_exe()?;
    for scheme in handler.schemes() {
        let changed = if enabled {
            take_over(scheme, &handler.command(&launcher))
        } else {
            give_back(scheme, handler.client(), &launcher)
        };
        changed.with_context(|| format!("Windows kept {scheme} links as they were"))?;
    }
    Ok(())
}

fn take_over(scheme: &str, command: &str) -> anyhow::Result<()> {
    let key = command_key(scheme);
    match current_command(scheme, "") {
        Some(current) if current == command => return Ok(()),
        Some(current) => registry::set_user_text(&key, PREVIOUS_COMMAND, &current)?,
        None => {
            let scheme_key = format!(r"Software\Classes\{scheme}");
            registry::set_user_text(&scheme_key, "", "URL: Roblox Protocol")?;
            registry::set_user_text(&scheme_key, "URL Protocol", "")?;
        }
    }
    registry::set_user_text(&key, "", command)?;
    Ok(())
}

fn give_back(scheme: &str, client: Client, launcher: &Path) -> anyhow::Result<()> {
    let key = command_key(scheme);
    let runs = |command: &str, program: &Path| {
        installations::program_in(command).is_some_and(|found| Path::new(found) == program)
    };
    if !current_command(scheme, "").is_some_and(|current| runs(&current, launcher)) {
        return Ok(());
    }
    let previous = current_command(scheme, PREVIOUS_COMMAND).filter(|command| {
        installations::program_in(command)
            .map(Path::new)
            .is_some_and(|program| program != launcher && program.is_file())
    });
    let restored = previous.or_else(|| {
        roblox::executable(client).map(|roblox| format!("\"{}\" %1", roblox.display()))
    });
    match restored {
        Some(command) => registry::set_user_text(&key, "", &command)?,
        None => registry::delete_user_value(&key, "")?,
    }
    registry::delete_user_value(&key, PREVIOUS_COMMAND)?;
    Ok(())
}

fn current_command(scheme: &str, value: &str) -> Option<String> {
    registry::text(HKEY_CURRENT_USER, &command_key(scheme), value)?
        .into_string()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_it_off_gives_links_back_to_whoever_had_them() {
        let scheme = "xylarblox-test-links";
        let key = command_key(scheme);
        let launcher = Path::new(r"C:\ProBlox\ProBlox.exe");
        let explorer = Path::new(&std::env::var_os("SystemRoot").unwrap()).join("explorer.exe");
        let original = format!("\"{}\" %1", explorer.display());
        registry::set_user_text(&key, "", &original).unwrap();

        let command = Handler::RobloxLinks.command(launcher);
        take_over(scheme, &command).unwrap();
        take_over(scheme, &command).unwrap();
        assert_eq!(current_command(scheme, ""), Some(command));

        give_back(scheme, Client::Player, launcher).unwrap();
        assert_eq!(current_command(scheme, ""), Some(original.clone()));
        assert_eq!(current_command(scheme, PREVIOUS_COMMAND), None);

        give_back(scheme, Client::Player, launcher).unwrap();
        assert_eq!(current_command(scheme, ""), Some(original));
        registry::delete_user_value(&key, "").unwrap();
    }
}
