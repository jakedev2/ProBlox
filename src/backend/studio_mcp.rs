use super::runners::Runner;
use super::{desktop_entries, prefix, roblox, rosemary_features, studio_runner};
use crate::localization::tr;
use crate::state::{AppState, Client};
use crate::utils::{find_in_path, is_executable_file, is_running_in_flatpak};
use anyhow::{Context, ensure};
use gtk::glib;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub const COMMAND_LINE_OPTION: &str = "--studio-mcp";
const SERVER_NAME: &str = "roblox-studio";
const SERVER_INSIDE_APP: &str = "Contents/MacOS/StudioMCP";
const ROSEMARY_NEEDS_TO_KNOW: &str = "SecTrustEvaluateWithError";
const PROGRAM_FOLDERS_IN_HOME: [&str; 4] =
    [".local/bin", ".claude/local", ".npm-global/bin", ".bun/bin"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    NeedsStudio,
    NeedsNewerRosemary,
    Ready,
}

pub fn readiness(state: &AppState) -> Readiness {
    let understands = studio_runner(state)
        .filter(Runner::is_installed)
        .is_some_and(|runner| {
            rosemary_features::understands(&runner.executable, ROSEMARY_NEEDS_TO_KNOW)
        });
    if !server_path().is_file() {
        Readiness::NeedsStudio
    } else if !understands {
        Readiness::NeedsNewerRosemary
    } else {
        Readiness::Ready
    }
}

fn server_path() -> PathBuf {
    roblox::app_path(Client::Studio).join(SERVER_INSIDE_APP)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiTool {
    ClaudeCode,
    Codex,
}

impl AiTool {
    pub const ALL: [Self; 2] = [Self::ClaudeCode, Self::Codex];

    pub fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude Code",
            Self::Codex => "Codex",
        }
    }

    fn program(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude",
            Self::Codex => "codex",
        }
    }

    fn for_every_project(self) -> &'static [&'static str] {
        match self {
            Self::ClaudeCode => &["--scope", "user"],
            Self::Codex => &[],
        }
    }

    fn executable(self) -> Option<PathBuf> {
        if is_running_in_flatpak() {
            return None;
        }
        find_in_path(self.program()).or_else(|| {
            PROGRAM_FOLDERS_IN_HOME
                .iter()
                .map(|folder| glib::home_dir().join(folder).join(self.program()))
                .find(|program| is_executable_file(program))
        })
    }

    fn run(self, words: &[&str]) -> anyhow::Result<()> {
        let program = self
            .executable()
            .with_context(|| format!("{} isn't installed", self.name()))?;
        let output = Command::new(program)
            .args(words)
            .current_dir(glib::home_dir())
            .stdin(Stdio::null())
            .output()?;
        ensure!(
            output.status.success(),
            "{} answered: {}",
            self.name(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
        Ok(())
    }

    pub fn status(self) -> ConnectionStatus {
        if self.executable().is_none() {
            ConnectionStatus::NotInstalled
        } else if self.run(&["mcp", "get", SERVER_NAME]).is_ok() {
            ConnectionStatus::Connected
        } else {
            ConnectionStatus::Available
        }
    }

    pub fn connect(self) -> anyhow::Result<()> {
        let server = server_command()?;
        let mut words = vec!["mcp", "add"];
        words.extend(self.for_every_project());
        words.extend([SERVER_NAME, "--"]);
        words.extend(server.iter().map(String::as_str));
        self.run(&words)
    }

    pub fn disconnect(self) -> anyhow::Result<()> {
        let mut words = vec!["mcp", "remove"];
        words.extend(self.for_every_project());
        words.push(SERVER_NAME);
        self.run(&words)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStatus {
    NotInstalled,
    Available,
    Connected,
}

pub fn settings_for_other_tools() -> anyhow::Result<String> {
    settings_starting(&server_command()?)
}

fn settings_starting(server: &[String]) -> anyhow::Result<String> {
    let (program, arguments) = server.split_first().context("There's nothing to start")?;
    let settings = serde_json::json!({
        "mcpServers": { SERVER_NAME: { "command": program, "args": arguments } }
    });
    Ok(serde_json::to_string_pretty(&settings)?)
}

fn server_command() -> anyhow::Result<Vec<String>> {
    let mut command = desktop_entries::launcher_words()?;
    command.push(COMMAND_LINE_OPTION.to_owned());
    Ok(command)
}

pub fn become_the_server() -> anyhow::Error {
    match command_of_the_server() {
        Ok(mut command) => command.exec().into(),
        Err(error) => error,
    }
}

fn command_of_the_server() -> anyhow::Result<Command> {
    let state = AppState::load();
    let server = server_path();
    ensure!(
        server.is_file(),
        tr("Install Roblox Studio in ProBlox first.")
    );
    let runner = studio_runner(&state)
        .filter(Runner::is_installed)
        .context("Rosemary isn't installed. Open ProBlox once and install it.")?;
    let mut command = Command::new(runner.executable);
    command.arg(server);
    if let Some(prefix_directory) = prefix::directory_for(&state.prefix()) {
        command.env("ROSEMARY_PREFIX", prefix_directory);
    }
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_tools_get_the_program_and_its_arguments_apart() {
        let words = ["flatpak", "run", "org.xylarblox.XylarBlox", "--studio-mcp"];
        let settings = settings_starting(&words.map(str::to_owned)).unwrap();
        let settings: serde_json::Value = serde_json::from_str(&settings).unwrap();
        let server = &settings["mcpServers"][SERVER_NAME];
        assert_eq!(server["command"], "flatpak");
        assert_eq!(server["args"].as_array().unwrap().len(), 3);
    }
}
