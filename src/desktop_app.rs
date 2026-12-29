use crate::state::AppState;
use crate::xylarblox::XylarBlox;
use crate::{backend, command_line, utils};
use adw::{Application, prelude::*};
use gtk::{gio, glib};
use std::cell::OnceCell;
use std::rc::Rc;

use crate::APP_ID;

const RENDERER_VARIABLE: &str = "GSK_RENDERER";
#[cfg(target_os = "linux")]
const OPENGL_RENDERER: &str = "gl";

pub fn run() -> glib::ExitCode {
    if let Some(exit_code) = command_line::run_report_if_requested() {
        return exit_code;
    }
    keep_libadwaita_styles();
    #[cfg(windows)]
    unsafe {
        let _ = glib::setenv(RENDERER_VARIABLE, "cairo", false);
    }
    #[cfg(target_os = "linux")]
    draw_videos_without_copying_them();

    let app = Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    command_line::add_options(&app);
    let xylarblox: Rc<OnceCell<Rc<XylarBlox>>> = Rc::default();

    app.connect_startup(glib::clone!(
        #[strong]
        xylarblox,
        move |app| {
            let state = AppState::load();
            backend::initialize(&state);
            utils::register_bundled_fonts();
            let provider = crate::theme::install();
            state.follow_properties(&["theme", "app-font", "wallpaper-accent"], move |state| {
                crate::theme::apply(
                    &provider,
                    state.theme(),
                    state.app_font(),
                    &state.wallpaper_accent(),
                )
            });
            app.connect_shutdown(glib::clone!(
                #[strong]
                state,
                move |_| {
                    #[cfg(target_os = "windows")]
                    backend::leave(&state);
                    state.save_pending_changes();
                }
            ));
            xylarblox.get_or_init(|| XylarBlox::start(app, &state));
            crate::smoke::schedule_if_requested(app, &state);
        }
    ));

    app.connect_command_line(glib::clone!(
        #[strong]
        xylarblox,
        move |app, command_line| {
            if command_line::asks_for_settings(command_line) {
                app.activate_action("show-settings", None);
                return glib::ExitCode::SUCCESS;
            }
            if let Some(xylarblox) = xylarblox.get() {
                match command_line::launch_requested_by(command_line) {
                    Some(request) => xylarblox.launch_directly(request),
                    None => xylarblox.activate(),
                }
            }
            glib::ExitCode::SUCCESS
        }
    ));

    app.connect_activate(move |_| {
        if let Some(xylarblox) = xylarblox.get() {
            xylarblox.activate();
        }
    });

    app.run()
}

fn keep_libadwaita_styles() {
    unsafe { glib::unsetenv("GTK_THEME") };
}

#[cfg(target_os = "linux")]
fn draw_videos_without_copying_them() {
    let is_undecided = std::env::var_os(RENDERER_VARIABLE).is_none();
    if is_undecided && crate::state::saved_theme().is_video() {
        let _ = unsafe { glib::setenv(RENDERER_VARIABLE, OPENGL_RENDERER, false) };
    }
}
