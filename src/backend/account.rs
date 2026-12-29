use super::download::remove_directory_if_present;
use super::{prefix, session_vault, web_window};
use crate::localization::tr;
use crate::state::AppState;
use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub const USERS_INSIDE_PREFIX: &str = "root/Users";
pub const COOKIES_INSIDE_USER: &str = "Library/Cookies";
const COOKIE_FILE_PREFIX: &str = "com.roblox.";
const COOKIE_FILE_SUFFIX: &str = ".cookies.tsv";
const SESSION_COOKIE: &str = "ROBLOSECURITY";
const ROBLOX_DOMAIN: &str = "roblox.com";
const FOLDER_ONLY_FOR_THE_OWNER: u32 = 0o700;
const FILE_ONLY_FOR_THE_OWNER: u32 = 0o600;

pub fn refresh(state: &AppState) {
    let prefix_directory = prefix::directory_for(&state.prefix());
    if let Some(prefix_directory) = &prefix_directory
        && let Err(error) = hide_session_from_other_accounts(prefix_directory)
    {
        eprintln!("Couldn't hide the Roblox session from other accounts: {error}");
    }
    let signed_in =
        prefix_directory.is_some_and(|prefix_directory| is_signed_in(&prefix_directory));
    state.set_signed_in(signed_in);
}

pub fn sign_out(state: &AppState) {
    if state.running() {
        state.report_error(tr(
            "Quit Roblox first. While it's open it would write the session back.",
        ));
        return;
    }
    let Some(prefix_directory) = prefix::directory_for(&state.prefix()) else {
        state.report_error(tr("Signing out only works for the prefix ProBlox manages."));
        return;
    };

    let failed = remove_session(&prefix_directory);
    if !failed.is_empty() {
        state.report_error(&format!("Signing out failed:\n{}", failed.join("\n")));
    }
    refresh(state);
}

pub fn session_cookie(prefix_directory: &Path) -> Option<String> {
    cookie_files(prefix_directory)
        .iter()
        .filter_map(|file| fs::read_to_string(file).ok())
        .chain(session_vault::saved_cookies(prefix_directory))
        .find_map(|cookies| cookies.lines().find_map(session_in_line))
}

pub fn holds_session(cookies: &str) -> bool {
    cookies.lines().any(|line| session_in_line(line).is_some())
}

fn session_in_line(line: &str) -> Option<String> {
    let mut fields = line.split('\t');
    let (name, value, domain) = (fields.next()?, fields.next()?, fields.next()?);
    let belongs_to_roblox = domain.trim_start_matches('.') == ROBLOX_DOMAIN
        || domain.ends_with(&format!(".{ROBLOX_DOMAIN}"));
    (name.trim_start_matches('.') == SESSION_COOKIE && belongs_to_roblox && !value.is_empty())
        .then(|| value.to_owned())
}

pub fn remove_session(prefix_directory: &Path) -> Vec<String> {
    let web_window_data = web_window::data_directory(Some(prefix_directory));
    let web_window_failure = remove_directory_if_present(&web_window_data)
        .err()
        .map(|error| format!("{}: {error:#}", web_window_data.display()));
    let vault_failure = session_vault::forget(prefix_directory)
        .err()
        .map(|error| format!("{error:#}"));
    cookie_files(prefix_directory)
        .into_iter()
        .filter_map(|file| {
            fs::remove_file(&file)
                .err()
                .map(|error| format!("{}: {error}", file.display()))
        })
        .chain(web_window_failure)
        .chain(vault_failure)
        .collect()
}

fn is_signed_in(prefix_directory: &Path) -> bool {
    cookie_files(prefix_directory)
        .iter()
        .filter_map(|file| fs::read_to_string(file).ok())
        .any(|cookies| cookies.contains(SESSION_COOKIE))
        || session_vault::is_signed_in(prefix_directory)
}

fn hide_session_from_other_accounts(prefix_directory: &Path) -> io::Result<()> {
    let web_window_data = web_window::data_directory(Some(prefix_directory));
    for folder in cookie_folders(prefix_directory)
        .into_iter()
        .chain([web_window_data])
        .filter(|folder| folder.is_dir())
    {
        fs::set_permissions(folder, Permissions::from_mode(FOLDER_ONLY_FOR_THE_OWNER))?;
    }
    for file in cookie_files(prefix_directory) {
        fs::set_permissions(file, Permissions::from_mode(FILE_ONLY_FOR_THE_OWNER))?;
    }
    Ok(())
}

fn cookie_folders(prefix_directory: &Path) -> Vec<PathBuf> {
    fs::read_dir(prefix_directory.join(USERS_INSIDE_PREFIX))
        .into_iter()
        .flatten()
        .flatten()
        .map(|user| user.path().join(COOKIES_INSIDE_USER))
        .collect()
}

fn cookie_files(prefix_directory: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = cookie_folders(prefix_directory)
        .into_iter()
        .flat_map(|folder| fs::read_dir(folder).into_iter().flatten().flatten())
        .map(|cookies| cookies.path())
        .filter(|file| is_roblox_cookie_file(file))
        .collect();
    files.sort();
    files
}

fn is_roblox_cookie_file(file: &Path) -> bool {
    file.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name.starts_with(COOKIE_FILE_PREFIX) && name.ends_with(COOKIE_FILE_SUFFIX)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_robloxs_own_session_cookie_is_used() {
        assert_eq!(
            session_in_line(".ROBLOSECURITY\tabc\t.roblox.com\t/\t1\t99"),
            Some("abc".to_owned())
        );
        for line in [
            ".ROBLOSECURITY\tabc\tnotroblox.com\t/\t1\t99",
            "Other\tabc\t.roblox.com\t/\t1\t99",
            ".ROBLOSECURITY\t\t.roblox.com\t/\t1\t99",
        ] {
            assert_eq!(session_in_line(line), None);
        }
    }

    #[test]
    fn finds_only_roblox_cookie_files_of_every_user() {
        let root = std::env::temp_dir().join(format!("xylarblox-account-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for user in ["a", "b"] {
            let cookies = root
                .join(USERS_INSIDE_PREFIX)
                .join(user)
                .join(COOKIES_INSIDE_USER);
            fs::create_dir_all(&cookies).unwrap();
            fs::write(
                cookies.join("com.roblox.RobloxPlayer.cookies.tsv"),
                "x ROBLOSECURITY y",
            )
            .unwrap();
            fs::write(cookies.join("other.cookies.tsv"), "").unwrap();
        }

        assert_eq!(cookie_files(&root).len(), 2);
        assert!(is_signed_in(&root));
        for file in cookie_files(&root) {
            fs::remove_file(file).unwrap();
        }
        assert!(!is_signed_in(&root));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn other_accounts_cannot_read_the_session() {
        let root = std::env::temp_dir().join(format!("xylarblox-session-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let folder = root
            .join(USERS_INSIDE_PREFIX)
            .join("a")
            .join(COOKIES_INSIDE_USER);
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("com.roblox.RobloxPlayer.cookies.tsv");
        fs::write(&file, "x ROBLOSECURITY y").unwrap();
        fs::set_permissions(&folder, Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&file, Permissions::from_mode(0o644)).unwrap();

        hide_session_from_other_accounts(&root).unwrap();

        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&folder), FOLDER_ONLY_FOR_THE_OWNER);
        assert_eq!(mode(&file), FILE_ONLY_FOR_THE_OWNER);
        assert!(is_signed_in(&root));
        let _ = fs::remove_dir_all(&root);
    }
}
