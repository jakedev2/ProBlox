use super::account::{self, COOKIES_INSIDE_USER, USERS_INSIDE_PREFIX};
use super::{paths, prefix, session_vault, web_window};
use crate::localization::tr;
use crate::state::{AppState, MAIN_ACCOUNT};
use anyhow::Context;
use gtk::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};

const LONGEST_NAME: usize = 32;

pub fn names(state: &AppState) -> Vec<String> {
    let mut names = vec![MAIN_ACCOUNT.to_owned()];
    names.extend(state.other_accounts());
    names
}

pub fn add(state: &AppState, name: &str) {
    let name = name.trim();
    if name.is_empty() || !can_change(state) {
        return;
    }
    if name.chars().count() > LONGEST_NAME {
        state.report_error(&format!(
            "Account names can have up to {LONGEST_NAME} characters."
        ));
        return;
    }
    if names(state).iter().any(|known| known == name) {
        state.report_error(&format!("There's already an account called {name}."));
        return;
    }
    let mut others = state.other_accounts();
    others.push(name.to_owned());
    state.set_other_accounts(others);
    switch_to(state, name);
}

pub fn switch_to(state: &AppState, name: &str) {
    let current = state.account();
    if current == name || !can_change(state) {
        return;
    }
    let Some(prefix_directory) = prefix::directory_for(&state.prefix()) else {
        return;
    };
    match swap(
        &prefix_directory,
        &parked_directory(&prefix_directory, &current),
        &parked_directory(&prefix_directory, name),
    ) {
        Ok(()) => {
            state.set_account(name);
            refresh_sign_in(state);
        }
        Err(error) => {
            state.report_error(&format!("Switching accounts failed: {error:#}"));
            state.notify("account");
        }
    }
}

pub fn remove_current(state: &AppState) {
    let current = state.account();
    if current == MAIN_ACCOUNT || !can_change(state) {
        return;
    }
    switch_to(state, MAIN_ACCOUNT);
    if state.account() != MAIN_ACCOUNT {
        return;
    }
    let mut others = state.other_accounts();
    others.retain(|name| *name != current);
    state.set_other_accounts(others);

    let Some(prefix_directory) = prefix::directory_for(&state.prefix()) else {
        return;
    };
    let parked = parked_directory(&prefix_directory, &current);
    let mut failures = account::remove_session(&parked);
    if let Err(error) = super::download::remove_directory_if_present(&parked) {
        failures.push(format!("{error:#}"));
    }
    if !failures.is_empty() {
        state.report_error(&format!(
            "Some of {current}'s files are still there:\n{}",
            failures.join("\n")
        ));
    }
}

pub fn directory_beside(state: &AppState, name: &str) -> Option<PathBuf> {
    let is_another_account =
        name != state.account() && names(state).iter().any(|known| known == name);
    prefix::directory_for(&state.prefix())
        .filter(|_| is_another_account)
        .map(|prefix_directory| parked_directory(&prefix_directory, name))
}

pub fn session_directories(state: &AppState) -> Vec<PathBuf> {
    let Some(prefix_directory) = prefix::directory_for(&state.prefix()) else {
        return Vec::new();
    };
    let parked = names(state)
        .into_iter()
        .filter(|name| *name != state.account())
        .map(|name| parked_directory(&prefix_directory, &name));
    std::iter::once(prefix_directory.clone())
        .chain(parked)
        .collect()
}

fn can_change(state: &AppState) -> bool {
    if state.running() || state.busy() {
        state.report_error(tr("Quit Roblox before you change accounts."));
        return false;
    }
    if prefix::directory_for(&state.prefix()).is_none() {
        state.report_error(tr("Accounts only work with the prefix ProBlox manages."));
        return false;
    }
    true
}

fn refresh_sign_in(state: &AppState) {
    account::refresh(state);
    state.notify("signed-in");
}

fn parked_directory(prefix_directory: &Path, name: &str) -> PathBuf {
    let identity = prefix_directory.join(name);
    paths::xylarblox_data_directory()
        .join("accounts")
        .join(web_window::data_name(Some(&identity)))
}

struct Move {
    from: PathBuf,
    to: PathBuf,
}

impl Move {
    fn undo(self) -> anyhow::Result<()> {
        fs::rename(&self.to, &self.from).with_context(|| {
            format!(
                "{} couldn't be moved back to {}",
                self.to.display(),
                self.from.display()
            )
        })
    }
}

fn swap(prefix_directory: &Path, leaving: &Path, arriving: &Path) -> anyhow::Result<()> {
    let _session_files = session_vault::session_files();
    let mut moves = Vec::new();
    let swapped = move_session(prefix_directory, leaving, &mut moves)
        .and_then(|()| move_session(arriving, prefix_directory, &mut moves));
    if swapped.is_err() {
        undo_all(moves).context("The previous account couldn't be put back")?;
    }
    swapped
}

fn undo_all(moves: Vec<Move>) -> anyhow::Result<()> {
    let failures: Vec<anyhow::Error> = moves
        .into_iter()
        .rev()
        .filter_map(|done| done.undo().err())
        .collect();
    failures.into_iter().next().map_or(Ok(()), Err)
}

fn move_session(from: &Path, to: &Path, moves: &mut Vec<Move>) -> anyhow::Result<()> {
    for user in fs::read_dir(from.join(USERS_INSIDE_PREFIX))
        .into_iter()
        .flatten()
        .flatten()
    {
        let destination = to.join(USERS_INSIDE_PREFIX).join(user.file_name());
        move_if_present(
            user.path().join(COOKIES_INSIDE_USER),
            destination.join(COOKIES_INSIDE_USER),
            moves,
        )?;
    }
    move_if_present(
        web_window::data_directory(Some(from)),
        web_window::data_directory(Some(to)),
        moves,
    )?;
    move_if_present(
        session_vault::sealed_file(from),
        session_vault::sealed_file(to),
        moves,
    )
}

fn move_if_present(from: PathBuf, to: PathBuf, moves: &mut Vec<Move>) -> anyhow::Result<()> {
    if from.symlink_metadata().is_err() {
        return Ok(());
    }
    anyhow::ensure!(
        to.symlink_metadata().is_err(),
        "{} is in the way",
        to.display()
    );
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::rename(&from, &to)
        .with_context(|| format!("{} couldn't be moved to {}", from.display(), to.display()))?;
    moves.push(Move { from, to });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAYER: &str = "com.roblox.RobloxPlayer.cookies.tsv";

    fn cookies(directory: &Path) -> PathBuf {
        directory
            .join(USERS_INSIDE_PREFIX)
            .join("someone")
            .join(COOKIES_INSIDE_USER)
    }

    fn sign_in(directory: &Path, session: &str) {
        fs::create_dir_all(cookies(directory)).unwrap();
        fs::write(cookies(directory).join(PLAYER), session).unwrap();
    }

    fn session(directory: &Path) -> Option<String> {
        fs::read_to_string(cookies(directory).join(PLAYER)).ok()
    }

    #[test]
    fn each_account_keeps_its_own_session() {
        let root = std::env::temp_dir().join(format!("xylarblox-swap-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let [prefix, first, second] = ["prefix", "first", "second"].map(|name| root.join(name));

        sign_in(&prefix, "one");
        swap(&prefix, &first, &second).unwrap();
        assert_eq!(session(&prefix), None);

        sign_in(&prefix, "two");
        swap(&prefix, &second, &first).unwrap();
        assert_eq!(session(&prefix).as_deref(), Some("one"));
        assert_eq!(session(&second).as_deref(), Some("two"));

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_failed_switch_changes_nothing() {
        let root = std::env::temp_dir().join(format!("xylarblox-stuck-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let [prefix, first, second] = ["prefix", "first", "second"].map(|name| root.join(name));

        sign_in(&prefix, "one");
        sign_in(&first, "in the way");
        assert!(swap(&prefix, &first, &second).is_err());
        assert_eq!(session(&prefix).as_deref(), Some("one"));

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_switch_that_fails_halfway_puts_everything_back() {
        let root = std::env::temp_dir().join(format!("xylarblox-halfway-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let [prefix, first, second] = ["prefix", "first", "second"].map(|name| root.join(name));
        let cookies_of = |directory: &Path, user: &str| {
            directory
                .join(USERS_INSIDE_PREFIX)
                .join(user)
                .join(COOKIES_INSIDE_USER)
        };
        let users = ["a", "b", "c"];
        for user in users {
            fs::create_dir_all(cookies_of(&prefix, user)).unwrap();
        }
        let last_moved = fs::read_dir(prefix.join(USERS_INSIDE_PREFIX))
            .unwrap()
            .last()
            .unwrap()
            .unwrap()
            .file_name();
        fs::create_dir_all(cookies_of(&first, last_moved.to_str().unwrap())).unwrap();

        assert!(swap(&prefix, &first, &second).is_err());
        for user in users {
            assert!(cookies_of(&prefix, user).is_dir(), "{user}");
        }

        fs::remove_dir_all(&root).unwrap();
    }
}
