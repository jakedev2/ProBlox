use super::{launch, neural_rendering, touchpad};
use crate::state::{AUTOMATIC_SIZE, AppState, Client, NO_FPS_LIMIT, SHARPEST};
use crate::utils::{find_in_path, is_executable_file};
use anyhow::Context;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const PROGRAM: &str = "gamescope";
const FLATPAK_PROGRAM: &str = "/usr/lib/extensions/vulkan/gamescope/bin/gamescope";
pub const HIDDEN_CURSOR_LETS_IT_LOCK_THE_MOUSE: (&str, &str) =
    ("SDL_MOUSE_RELATIVE_CURSOR_VISIBLE", "0");
const EXIT_STATUS_FILE: &str = "xylarblox-gamescope-status";
const BACKEND_OPTION: &str = "--backend";
const BACKEND_WITH_TOUCHPADS_AND_VULKAN_LAYERS: &str = "sdl";
const SUCCESS: &str = "0";
const RUN_THEN_LET_GAMESCOPE_CLOSE: &str = r#"status_file=$1
shift
"$@"
status=$?
echo "$status" > "$status_file"
"$0" server --stop > /dev/null 2>&1
exit "$status""#;

#[derive(Clone, Copy)]
struct Screen {
    width: u32,
    height: u32,
    refresh_rate: Option<u32>,
}

pub fn is_installed() -> bool {
    program().is_some()
}

pub fn is_used(state: &AppState, client: Client) -> bool {
    state.gamescope()
        && client == Client::Player
        && !state.vr()
        && !launch::launch_wrapper_for(state, client).contains(PROGRAM)
}

pub fn command_words(state: &AppState, rosemary: &Path) -> anyhow::Result<Vec<OsString>> {
    let program = program().context(
        "Gamescope isn't installed. Install the gamescope package, or turn it off in Settings.",
    )?;
    let status_file = exit_status_file();
    forget_exit_status(&status_file)?;

    let neural_rendering = neural_rendering::is_used(state);
    let mut words = words_starting(program, neural_rendering);
    let needs_that_backend = neural_rendering || touchpad::is_present();
    if needs_that_backend && !state.gamescope_extra_options().contains(BACKEND_OPTION) {
        words.extend([BACKEND_OPTION, BACKEND_WITH_TOUCHPADS_AND_VULKAN_LAYERS].map(Into::into));
    }
    words.extend(
        options(state, current_screen())?
            .into_iter()
            .map(Into::into),
    );
    words.push("--".into());
    words.extend(words_keeping_neural_rendering_out_of_roblox(
        neural_rendering,
    ));
    words.extend(["sh", "-c", RUN_THEN_LET_GAMESCOPE_CLOSE].map(Into::into));
    words.push(rosemary.into());
    words.push(status_file.into());
    Ok(words)
}

fn words_starting(program: PathBuf, neural_rendering: bool) -> Vec<OsString> {
    let mut words: Vec<OsString> = Vec::new();
    if neural_rendering {
        words.extend([
            "env".into(),
            format!("{}=1", neural_rendering::SWITCH_VARIABLE).into(),
        ]);
    }
    words.push(program.into_os_string());
    words
}

fn words_keeping_neural_rendering_out_of_roblox(neural_rendering: bool) -> Vec<OsString> {
    if neural_rendering {
        ["env", "-u", neural_rendering::SWITCH_VARIABLE]
            .map(Into::into)
            .to_vec()
    } else {
        Vec::new()
    }
}

pub fn limits_fps(state: &AppState, client: Client) -> bool {
    state.gamescope_limits_fps() && is_used(state, client)
}

pub fn refresh_rate(state: &AppState) -> Option<u32> {
    let limit = state.gamescope_fps_limit();
    if state.gamescope_limits_fps() && limit != NO_FPS_LIMIT {
        Some(limit)
    } else {
        current_screen()?.refresh_rate
    }
}

pub fn roblox_failed() -> bool {
    fs::read_to_string(exit_status_file()).is_ok_and(|status| status.trim() != SUCCESS)
}

fn options(state: &AppState, screen: Option<Screen>) -> anyhow::Result<Vec<String>> {
    let mut options = Vec::new();
    let mut add_number = |option: &str, number: u32| {
        if number > 0 {
            options.extend([option.to_owned(), number.to_string()]);
        }
    };

    let screen_size = screen.map_or((AUTOMATIC_SIZE, AUTOMATIC_SIZE), |screen| {
        (screen.width, screen.height)
    });
    let upscaling = state.gamescope_upscaling();
    let chosen_output = (
        state.gamescope_output_width(),
        state.gamescope_output_height(),
    );
    let chosen_game = (state.gamescope_game_width(), state.gamescope_game_height());
    let output = if upscaling {
        chosen_or(chosen_output, screen_size)
    } else {
        screen_size
    };
    let game = if upscaling {
        chosen_or(chosen_game, output)
    } else {
        output
    };
    add_number("-W", output.0);
    add_number("-H", output.1);
    add_number("-w", game.0);
    add_number("-h", game.1);
    if state.gamescope_limits_fps() {
        add_number("-r", state.gamescope_fps_limit());
        add_number("-o", state.gamescope_unfocused_fps_limit());
    }

    if upscaling {
        let upscaler = state.gamescope_upscaler();
        options.extend(upscaler.gamescope_options().iter().map(ToString::to_string));
        if upscaler.can_sharpen() {
            let softness = SHARPEST.saturating_sub(state.gamescope_sharpness());
            options.extend(["--sharpness".to_owned(), softness.to_string()]);
        }
    }
    options.extend(
        state
            .gamescope_window()
            .gamescope_option()
            .map(str::to_owned),
    );
    if !state.gamescope_frees_mouse() {
        options.push("--force-grab-cursor".to_owned());
    }
    if state.gamescope_adaptive_sync() {
        options.push("--adaptive-sync".to_owned());
    }
    options.extend(extra_options(&state.gamescope_extra_options())?);
    Ok(options)
}

fn chosen_or(chosen: (u32, u32), fallback: (u32, u32)) -> (u32, u32) {
    if chosen == (AUTOMATIC_SIZE, AUTOMATIC_SIZE) {
        fallback
    } else {
        chosen
    }
}

fn extra_options(text: &str) -> anyhow::Result<Vec<String>> {
    let options = shlex::split(text)
        .context("A quote in the Gamescope options is missing its closing pair.")?;
    anyhow::ensure!(
        !options.iter().any(|option| option == "--"),
        "Leave out -- from the Gamescope options. ProBlox adds it for you."
    );
    Ok(options)
}

pub fn extra_options_problem(text: &str) -> Option<String> {
    extra_options(text).err().map(|error| error.to_string())
}

pub fn screen_size() -> Option<(u32, u32)> {
    current_screen().map(|screen| (screen.width, screen.height))
}

fn current_screen() -> Option<Screen> {
    let display = gdk::Display::default()?;
    let monitor = gio::Application::default()
        .and_downcast::<gtk::Application>()
        .and_then(|application| application.windows().into_iter().next())
        .and_then(|window| window.surface())
        .and_then(|surface| display.monitor_at_surface(&surface))
        .or_else(|| display.monitors().item(0).and_downcast())?;
    let size = monitor.geometry();
    let in_pixels = |length: i32| (f64::from(length) * monitor.scale()).round() as u32;
    let refresh_rate = (f64::from(monitor.refresh_rate()) / 1000.0).round() as u32;
    Some(Screen {
        width: in_pixels(size.width()),
        height: in_pixels(size.height()),
        refresh_rate: (refresh_rate > 0).then_some(refresh_rate),
    })
}

fn program() -> Option<PathBuf> {
    find_in_path(PROGRAM).or_else(|| {
        Some(PathBuf::from(FLATPAK_PROGRAM)).filter(|program| is_executable_file(program))
    })
}

fn exit_status_file() -> PathBuf {
    glib::user_runtime_dir().join(EXIT_STATUS_FILE)
}

fn forget_exit_status(status_file: &Path) -> std::io::Result<()> {
    match fs::remove_file(status_file) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{GamescopeWindow, Upscaler};
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    const FULL_HD: Screen = Screen {
        width: 1920,
        height: 1080,
        refresh_rate: Some(144),
    };

    fn options_for(state: &AppState, screen: Option<Screen>) -> String {
        options(state, screen).unwrap().join(" ")
    }

    #[test]
    fn without_upscaling_roblox_fills_the_screen_at_its_own_size() {
        let state: AppState = glib::Object::new();
        assert_eq!(
            options_for(&state, Some(FULL_HD)),
            "-W 1920 -H 1080 -w 1920 -h 1080 -f --force-grab-cursor"
        );
        assert_eq!(options_for(&state, None), "-f --force-grab-cursor");
    }

    #[test]
    fn every_chosen_value_reaches_gamescope() {
        let state: AppState = glib::Object::new();
        state.set_gamescope_upscaling(true);
        state.set_gamescope_game_width(1280);
        state.set_gamescope_game_height(720);
        state.set_gamescope_sharpness(18);
        assert_eq!(
            options_for(&state, Some(FULL_HD)),
            "-W 1920 -H 1080 -w 1280 -h 720 -F fsr --sharpness 2 -f --force-grab-cursor"
        );

        state.set_gamescope_game_width(854);
        state.set_gamescope_game_height(480);
        state.set_gamescope_output_width(2560);
        state.set_gamescope_output_height(1440);
        state.set_gamescope_upscaler(Upscaler::Integer);
        state.set_gamescope_window(GamescopeWindow::Borderless);
        state.set_gamescope_limits_fps(true);
        state.set_gamescope_fps_limit(144);
        state.set_gamescope_unfocused_fps_limit(30);
        state.set_gamescope_frees_mouse(true);
        state.set_gamescope_adaptive_sync(true);
        state.set_gamescope_extra_options("-F sgsr");
        assert_eq!(
            options_for(&state, Some(FULL_HD)),
            "-W 2560 -H 1440 -w 854 -h 480 -r 144 -o 30 -S integer -b --adaptive-sync -F sgsr"
        );
    }

    #[test]
    fn empty_sizes_follow_the_screen() {
        let state: AppState = glib::Object::new();
        state.set_gamescope_upscaling(true);
        state.set_gamescope_game_width(AUTOMATIC_SIZE);
        state.set_gamescope_game_height(AUTOMATIC_SIZE);
        state.set_gamescope_upscaler(Upscaler::Linear);
        state.set_gamescope_window(GamescopeWindow::Windowed);
        assert_eq!(
            options_for(&state, Some(FULL_HD)),
            "-W 1920 -H 1080 -w 1920 -h 1080 -F linear --force-grab-cursor"
        );
    }

    #[test]
    fn broken_extra_options_are_explained() {
        assert_eq!(extra_options_problem("--sharpness 5"), None);
        assert!(extra_options_problem("--cursor 'a").is_some());
        assert!(extra_options_problem("-e -- sh").is_some());
    }

    #[test]
    fn studio_vr_and_a_gamescope_of_the_users_own_are_left_alone() {
        let state: AppState = glib::Object::new();
        state.set_gamescope(true);
        assert!(is_used(&state, Client::Player));
        assert!(!is_used(&state, Client::Studio));
        state.set_launch_wrapper("gamemoderun gamescope -f --");
        assert!(!is_used(&state, Client::Player));
        state.set_launch_wrapper("gamemoderun");
        assert!(is_used(&state, Client::Player));
        state.set_vr(true);
        assert!(!is_used(&state, Client::Player));
    }

    #[test]
    fn neural_rendering_reaches_gamescope_but_never_roblox() {
        let prints_the_variable = [
            "sh",
            "-c",
            r#"printf "${VKLayer_DLSS5-none} "; "$@""#,
            "gamescope",
        ];
        let seen_with = |neural_rendering| {
            let mut words = words_starting("env".into(), neural_rendering);
            words.extend(prints_the_variable.map(Into::into));
            words.extend(words_keeping_neural_rendering_out_of_roblox(
                neural_rendering,
            ));
            words.extend(prints_the_variable.map(Into::into));
            words.push("true".into());
            let output = Command::new(&words[0]).args(&words[1..]).output().unwrap();
            String::from_utf8(output.stdout).unwrap()
        };
        assert_eq!(seen_with(true), "1 none ");
        assert_eq!(seen_with(false), "none none ");
    }

    #[test]
    fn robloxs_exit_status_survives_and_its_server_is_stopped() {
        let folder = std::env::temp_dir().join(format!("xylarblox-gs-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let rosemary = folder.join("rosemary");
        fs::write(
            &rosemary,
            "#!/bin/sh\n[ \"$1\" = server ] && touch \"$(dirname \"$0\")/stopped\" && exit 0\nexit 3\n",
        )
        .unwrap();
        fs::set_permissions(&rosemary, fs::Permissions::from_mode(0o755)).unwrap();
        let status_file = folder.join("status");
        let status = Command::new("sh")
            .args(["-c", RUN_THEN_LET_GAMESCOPE_CLOSE])
            .args([&rosemary, &status_file])
            .args(["env", "A=b"])
            .args([&rosemary, Path::new("game")])
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(3));
        assert_eq!(fs::read_to_string(&status_file).unwrap().trim(), "3");
        assert!(folder.join("stopped").exists());
        fs::remove_dir_all(&folder).unwrap();
    }
}
