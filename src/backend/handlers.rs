use super::desktop_entries::{DesktopEntry, Opens};
use super::{mime_defaults, paths};
use crate::localization::tr;
use crate::state::Client;
use crate::utils::is_running_in_flatpak;
use anyhow::{Context, ensure};
use gtk::gio;
use gtk::prelude::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const PLACE_MIME_TYPES_FILE: &str = "org.xylarblox.XylarBlox.xml";
const PLACE_MIME_TYPES: &str = include_str!("../../data/org.xylarblox.XylarBlox.xml");

const STUDIO_SIGN_IN_SCHEME: &str = "roblox-studio-auth";
const OWN_DESKTOP_FILE_START: &str = "org.xylarblox.XylarBlox";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Handler {
    RobloxLinks,
    StudioLinks,
    StudioPlaces,
}

impl Handler {
    pub const ALL: [Self; 3] = [Self::RobloxLinks, Self::StudioLinks, Self::StudioPlaces];

    pub fn title(self) -> &'static str {
        match self {
            Self::RobloxLinks => tr("Handle Roblox links"),
            Self::StudioLinks => tr("Handle Roblox Studio links"),
            Self::StudioPlaces => tr("Handle place files"),
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::RobloxLinks => tr("The Play button on roblox.com (roblox:// and roblox-player:)"),
            Self::StudioLinks => {
                tr("Edit in Studio and Studio sign-in (roblox-studio: and roblox-studio-auth:)")
            }
            Self::StudioPlaces => {
                tr("Double-clicking an .rbxl or .rbxlx file starts Roblox Studio")
            }
        }
    }

    pub(super) fn entry(self) -> DesktopEntry {
        match self {
            Self::RobloxLinks => DesktopEntry {
                file_name: "org.xylarblox.XylarBlox.RobloxLinks.desktop".into(),
                client: Client::Player,
                name: "Roblox".into(),
                description: tr("Sends Roblox links to ProBlox").into(),
                command_line_option: Some("--roblox"),
                opens: Opens::Link,
                mime_types: &["x-scheme-handler/roblox", "x-scheme-handler/roblox-player"],
                shown_in_app_menu: false,
            },
            Self::StudioLinks => DesktopEntry {
                file_name: "org.xylarblox.XylarBlox.StudioLinks.desktop".into(),
                client: Client::Studio,
                name: "Roblox Studio".into(),
                description: "Sends Roblox Studio links to ProBlox".into(),
                command_line_option: Some("--studio"),
                opens: Opens::Link,
                mime_types: &[
                    "x-scheme-handler/roblox-studio",
                    "x-scheme-handler/roblox-studio-auth",
                ],
                shown_in_app_menu: false,
            },
            Self::StudioPlaces => DesktopEntry {
                file_name: "org.xylarblox.XylarBlox.StudioPlaces.desktop".into(),
                client: Client::Studio,
                name: "Roblox Studio".into(),
                description: "Sends Roblox place files to Roblox Studio through ProBlox".into(),
                command_line_option: Some("--studio"),
                opens: Opens::File,
                mime_types: &["application/x-roblox-rbxl", "application/x-roblox-rbxlx"],
                shown_in_app_menu: false,
            },
        }
    }
}

pub fn studio_sign_in_entry() -> DesktopEntry {
    DesktopEntry {
        file_name: "org.xylarblox.XylarBlox.StudioSignIn.desktop".into(),
        client: Client::Studio,
        name: "Roblox Studio".into(),
        description: "Brings a Roblox Studio sign-in back from the browser".into(),
        command_line_option: Some("--studio"),
        opens: Opens::Link,
        mime_types: &["x-scheme-handler/roblox-studio-auth"],
        shown_in_app_menu: false,
    }
}

pub enum StudioSignIn {
    ComesBack,
    GoesTo { app: String },
}

pub fn bring_studio_sign_in_back() -> anyhow::Result<StudioSignIn> {
    if is_running_in_flatpak() {
        return Ok(StudioSignIn::ComesBack);
    }
    if let Some(app) = gio::AppInfo::default_for_uri_scheme(STUDIO_SIGN_IN_SCHEME) {
        let is_xylarblox = app
            .id()
            .is_some_and(|id| id.starts_with(OWN_DESKTOP_FILE_START));
        return Ok(if is_xylarblox {
            StudioSignIn::ComesBack
        } else {
            StudioSignIn::GoesTo {
                app: app.display_name().into(),
            }
        });
    }
    let entry = studio_sign_in_entry();
    entry.add()?;
    mime_defaults::make_default(&entry.file_name, entry.mime_types)?;
    Ok(StudioSignIn::ComesBack)
}

pub fn is_enabled(handler: Handler) -> bool {
    let entry = handler.entry();
    entry.exists() && mime_defaults::is_default_for_all(&entry.file_name, entry.mime_types)
}

pub fn enable(handler: Handler) -> anyhow::Result<()> {
    if handler == Handler::StudioPlaces {
        install_place_mime_types()?;
    }
    let entry = handler.entry();
    entry.add()?;
    mime_defaults::make_default(&entry.file_name, entry.mime_types)
}

pub fn disable(handler: Handler) -> anyhow::Result<()> {
    let entry = handler.entry();
    mime_defaults::stop_being_default(&entry.file_name, entry.mime_types)?;
    entry.remove()?;
    if handler == Handler::StudioPlaces {
        remove_place_mime_types()?;
    }
    Ok(())
}

fn place_mime_types_path() -> PathBuf {
    paths::mime_directory()
        .join("packages")
        .join(PLACE_MIME_TYPES_FILE)
}

fn install_place_mime_types() -> anyhow::Result<()> {
    let path = place_mime_types_path();
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    fs::write(&path, PLACE_MIME_TYPES)
        .with_context(|| format!("Couldn't add the place file types to {}", path.display()))?;
    update_mime_database()
}

fn remove_place_mime_types() -> anyhow::Result<()> {
    let path = place_mime_types_path();
    if path.exists() {
        fs::remove_file(&path).with_context(|| format!("Couldn't remove {}", path.display()))?;
        update_mime_database()?;
    }
    Ok(())
}

fn update_mime_database() -> anyhow::Result<()> {
    let status = Command::new("update-mime-database")
        .arg(paths::mime_directory())
        .status()
        .context("Couldn't run update-mime-database to register place files")?;
    ensure!(
        status.success(),
        "update-mime-database couldn't register place files"
    );
    Ok(())
}
