use crate::backend::{self, LaunchRequest};
use crate::components::close_roblox_dialog::confirm_closing_roblox;
use crate::components::error_dialog::show_errors_from;
use crate::components::header::bar;
use crate::components::launch_window::{launch_window, present_unless_launch_finishes_soon};
use crate::components::logs_dialog::logs_dialog;
use crate::components::open_link_dialog::ask_before_opening_link;
use crate::components::play_action::PlayAction;
use crate::components::switch_roblox_dialog::ask_before_switching;
use crate::components::tray::{TrayIcon, TrayRequest};
use crate::components::update_banner::update_banner;
use crate::components::workspace_slide::workspace_slide;
#[cfg(target_os = "linux")]
use crate::custom_ui::CustomUi;
use crate::localization::tr;
use crate::pages::home::home_page;
use crate::pages::servers::servers_page;
use crate::pages::settings::settings_page;
use crate::state::{AppState, Client, LaunchMode};
use crate::utils::show_only_while_roblox_is_selected;
use adw::{Application, ApplicationWindow, ToolbarView, ViewStack, prelude::*};
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const PROPERTIES_THAT_DECIDE_STAYING_OPEN: [&str; 5] = [
    "busy",
    "running",
    "run-in-background",
    "launch-mode",
    "hide-launcher-while-playing",
];
const PROPERTIES_THAT_DECIDE_TRAY_ICON: [&str; 2] = ["run-in-background", "launch-mode"];

const SHORTCUTS: [(&str, &str); 6] = [
    ("app.show-home", "<Control>1"),
    ("app.show-servers", "<Control>2"),
    ("app.show-settings", "<Control>comma"),
    ("app.show-logs", "<Control>l"),
    ("app.quit", "<Control>q"),
    ("window.close", "<Control>w"),
];

#[derive(Clone, Copy)]
enum Page {
    Home,
    Servers,
    Settings,
    #[cfg(target_os = "linux")]
    Downloads,
}

impl Page {
    fn name(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Servers => "servers",
            Self::Settings => "settings",
            #[cfg(target_os = "linux")]
            Self::Downloads => "downloads",
        }
    }
}

pub struct XylarBlox {
    app: Application,
    state: AppState,
    window: ApplicationWindow,
    launch_window: ApplicationWindow,
    pages: ViewStack,
    #[cfg(target_os = "linux")]
    custom_ui: Rc<CustomUi>,
    tray_icon: RefCell<Option<TrayIcon>>,
    launched_directly: Cell<bool>,
    quits_once_roblox_exits: Cell<bool>,
    starts_once_roblox_exits: RefCell<Option<LaunchRequest>>,
}

impl XylarBlox {
    pub fn start(app: &Application, state: &AppState) -> Rc<Self> {
        let pages = pages(state);
        let window = window(app, state, &pages);
        #[cfg(windows)]
        crate::components::game_overlay::initialize(app, state);
        let xylarblox = Rc::new(Self {
            app: app.clone(),
            state: state.clone(),
            window,
            launch_window: launch_window(app, state),
            pages,
            #[cfg(target_os = "linux")]
            custom_ui: CustomUi::new(app, state),
            tray_icon: RefCell::new(None),
            launched_directly: Cell::new(false),
            quits_once_roblox_exits: Cell::new(false),
            starts_once_roblox_exits: RefCell::default(),
        });

        xylarblox.add_action("show-home", |xylarblox| xylarblox.show(Page::Home));
        xylarblox.add_action("show-servers", |xylarblox| {
            if xylarblox.state.selected_client() == Client::Player {
                xylarblox.show(Page::Servers);
            }
        });
        xylarblox.add_action("show-settings", |xylarblox| xylarblox.show(Page::Settings));
        xylarblox.add_action("show-logs", |xylarblox| xylarblox.show_logs());
        xylarblox.add_action("quit", Self::confirm_quit);
        for (action, shortcut) in SHORTCUTS {
            app.set_accels_for_action(action, &[shortcut]);
        }

        xylarblox.window.connect_visible_notify(glib::clone!(
            #[weak]
            xylarblox,
            move |_| xylarblox.quit_if_nothing_keeps_it_open()
        ));
        xylarblox.window.connect_close_request(glib::clone!(
            #[weak]
            xylarblox,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_| xylarblox.close_window()
        ));
        state.connect_roblox_menu_open_notify(glib::clone!(
            #[weak]
            xylarblox,
            move |_| xylarblox.make_room_for_roblox_menu()
        ));
        state.connect_busy_notify(glib::clone!(
            #[weak]
            xylarblox,
            move |state| {
                if state.busy() && state.roblox_menu_open() {
                    present_unless_launch_finishes_soon(&xylarblox.launch_window, state);
                }
            }
        ));
        state.connect_running_notify(glib::clone!(
            #[weak]
            xylarblox,
            move |_| xylarblox.adjust_window_to_running_roblox()
        ));
        state.connect_properties_notify(
            &PROPERTIES_THAT_DECIDE_STAYING_OPEN,
            glib::clone!(
                #[weak]
                xylarblox,
                move |_| xylarblox.quit_if_nothing_keeps_it_open()
            ),
        );
        state.follow_properties(
            &PROPERTIES_THAT_DECIDE_TRAY_ICON,
            glib::clone!(
                #[weak]
                xylarblox,
                move |_| xylarblox.show_tray_icon_when_wanted()
            ),
        );

        xylarblox
    }

    fn add_action(self: &Rc<Self>, name: &str, perform: impl Fn(&Rc<Self>) + 'static) {
        let action = gtk::gio::SimpleAction::new(name, None);
        action.connect_activate(glib::clone!(
            #[weak(rename_to = xylarblox)]
            self,
            move |_, _| perform(&xylarblox)
        ));
        self.app.add_action(&action);
    }

    fn show_logs(&self) {
        if self.window.visible_dialog().is_none() {
            self.window.present();
            logs_dialog(&self.state).present(Some(&self.window));
        }
    }

    pub fn activate(self: &Rc<Self>) {
        #[cfg(target_os = "linux")]
        if self.state.roblox_menu_open() && !self.state.running() {
            self.custom_ui.present();
            return;
        }
        if self.state.launch_mode() == LaunchMode::LaunchRoblox {
            self.start_launch(LaunchRequest::Roblox { link: None });
        } else {
            self.show(Page::Home);
        }
    }

    pub fn launch_directly(self: &Rc<Self>, request: LaunchRequest) {
        let asks_anyway = self.has_to_close_roblox_for(&request);
        if self.state.confirm_links() && request.link().is_some() && !asks_anyway {
            self.start_launch_once_confirmed(request);
        } else {
            self.start_launch(request);
        }
    }

    fn start_launch_once_confirmed(self: &Rc<Self>, request: LaunchRequest) {
        let window_was_hidden = !self.window.is_visible();
        self.window.present();
        let xylarblox = Rc::downgrade(self);
        ask_before_opening_link(&self.window, &request.destination(), move |confirmed| {
            let Some(xylarblox) = xylarblox.upgrade() else {
                return;
            };
            if confirmed {
                xylarblox.start_launch(request);
            }
            if window_was_hidden && (!confirmed || xylarblox.state.busy()) {
                xylarblox.window.set_visible(false);
            }
        });
    }

    fn start_launch(self: &Rc<Self>, request: LaunchRequest) {
        if backend::hand_to_running_roblox(&self.state, &request) {
            return;
        }
        if self.has_to_close_roblox_for(&request) {
            self.switch_once_confirmed(request);
            return;
        }
        if self.state.running() || self.state.busy() {
            self.show(Page::Home);
            return;
        }

        self.launched_directly.set(true);
        self.state.set_selected_client(request.client());
        backend::launch(&self.state, request);
        if self.state.busy() {
            present_unless_launch_finishes_soon(&self.launch_window, &self.state);
        }
    }

    fn has_to_close_roblox_for(&self, request: &LaunchRequest) -> bool {
        self.state.running()
            && !self.quits_once_roblox_exits.get()
            && request.sign_in_link().is_none()
            && !backend::running_roblox_takes(&self.state, request)
            && request.leads_somewhere_else_than(self.state.running_client())
    }

    fn switch_once_confirmed(self: &Rc<Self>, request: LaunchRequest) {
        let window_was_hidden = !self.window.is_visible();
        self.window.present();
        let xylarblox = Rc::downgrade(self);
        ask_before_switching(
            &self.window,
            self.state.running_client(),
            &request.destination(),
            move |confirmed| {
                let Some(xylarblox) = xylarblox.upgrade() else {
                    return;
                };
                if confirmed {
                    xylarblox.switch_to(request);
                }
                if window_was_hidden {
                    xylarblox.window.set_visible(false);
                }
            },
        );
    }

    fn switch_to(self: &Rc<Self>, request: LaunchRequest) {
        if self.state.running() {
            self.starts_once_roblox_exits.replace(Some(request));
            backend::stop(&self.state);
        } else {
            self.start_launch(request);
        }
    }

    fn start_what_waited_for_roblox(self: &Rc<Self>) {
        let xylarblox = self.clone();
        glib::idle_add_local_once(move || {
            if let Some(request) = xylarblox.starts_once_roblox_exits.take() {
                xylarblox.start_launch(request);
            }
        });
    }

    fn show(&self, page: Page) {
        self.launched_directly.set(false);
        self.pages.set_visible_child_name(page.name());
        self.window.present();
    }

    fn handle(self: &Rc<Self>, request: TrayRequest) {
        match request {
            TrayRequest::OpenHome => self.show(Page::Home),
            TrayRequest::OpenSettings => self.show(Page::Settings),
            TrayRequest::PerformPlayAction => {
                let action = PlayAction::for_client(&self.state, self.state.current_client());
                if action.is_available(&self.state) {
                    action.perform(&self.state);
                    self.show_launch_progress_beside_hidden_window();
                }
            }
            TrayRequest::JoinGame(place_id) => {
                self.state.set_selected_client(Client::Player);
                backend::join_game(&self.state, place_id);
                self.show_launch_progress_beside_hidden_window();
            }
            TrayRequest::Quit => self.confirm_quit(),
        }
    }

    fn show_launch_progress_beside_hidden_window(&self) {
        if self.state.busy() && !self.window.is_visible() {
            present_unless_launch_finishes_soon(&self.launch_window, &self.state);
        }
    }

    fn close_window(self: &Rc<Self>) -> glib::Propagation {
        if self.closing_ends_roblox() && !self.should_keep_running_without_window() {
            self.confirm_quit();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    }

    fn closing_ends_roblox(&self) -> bool {
        backend::ROBLOX_ENDS_WITH_XYLARBLOX && self.state.running()
    }

    fn confirm_quit(self: &Rc<Self>) {
        if !self.closing_ends_roblox() {
            self.app.quit();
            return;
        }
        self.window.present();
        let xylarblox = Rc::downgrade(self);
        confirm_closing_roblox(&self.window, move || {
            if let Some(xylarblox) = xylarblox.upgrade() {
                xylarblox.quit();
            }
        });
    }

    fn quit(&self) {
        if !self.state.running() {
            self.app.quit();
            return;
        }
        self.quits_once_roblox_exits.set(true);
        self.window.set_visible(false);
        backend::stop(&self.state);
    }

    fn make_room_for_roblox_menu(&self) {
        if self.state.roblox_menu_open() {
            self.window.set_visible(false);
        } else if self.launched_directly.get() || self.state.running() {
            self.quit_if_nothing_keeps_it_open();
        } else {
            self.show(Page::Home);
        }
    }

    fn adjust_window_to_running_roblox(self: &Rc<Self>) {
        if self.quits_once_roblox_exits.get() && !self.state.running() {
            self.app.quit();
            return;
        }
        if !self.state.running() && self.starts_once_roblox_exits.borrow().is_some() {
            self.start_what_waited_for_roblox();
            return;
        }
        if self.state.roblox_menu_open() {
            return;
        }
        if self.state.running() && self.state.hide_launcher_while_playing() {
            self.window.set_visible(false);
        } else if !self.state.running() && self.state.open_after_exit() {
            self.show(Page::Home);
        }
    }

    fn wants_tray_icon(&self) -> bool {
        self.state.run_in_background() || self.state.launch_mode() == LaunchMode::LaunchRoblox
    }

    fn should_keep_running_without_window(&self) -> bool {
        let can_be_reopened_from_tray = self.tray_icon.borrow().is_some();
        let launches_without_window =
            self.state.launch_mode() == LaunchMode::LaunchRoblox || self.launched_directly.get();
        let is_launching_right_away =
            launches_without_window && (self.state.busy() || self.state.running());
        let is_hidden_while_playing =
            self.state.hide_launcher_while_playing() && self.state.running();
        let is_watching_roblox = !backend::ROBLOX_ENDS_WITH_XYLARBLOX && self.state.running();
        let is_closing_roblox_first =
            self.quits_once_roblox_exits.get() || self.starts_once_roblox_exits.borrow().is_some();

        (self.state.run_in_background() && can_be_reopened_from_tray)
            || is_launching_right_away
            || is_hidden_while_playing
            || is_watching_roblox
            || is_closing_roblox_first
            || self.state.roblox_menu_open()
    }

    fn quit_if_nothing_keeps_it_open(&self) {
        if !self.window.is_visible() && !self.should_keep_running_without_window() {
            self.app.quit();
        }
    }

    fn show_tray_icon_when_wanted(self: &Rc<Self>) {
        let wants_tray_icon = self.wants_tray_icon();
        let has_tray_icon = self.tray_icon.borrow().is_some();

        if wants_tray_icon && !has_tray_icon {
            let xylarblox = Rc::downgrade(self);
            let tray_icon = TrayIcon::show(&self.state, move |request| {
                if let Some(xylarblox) = xylarblox.upgrade() {
                    xylarblox.handle(request);
                }
            });
            match tray_icon {
                Ok(tray_icon) => *self.tray_icon.borrow_mut() = Some(tray_icon),
                Err(error) => eprintln!("Failed to show the tray icon: {error}"),
            }
        } else if !wants_tray_icon && has_tray_icon {
            self.tray_icon.borrow_mut().take();
        }
    }
}

fn pages(state: &AppState) -> ViewStack {
    let pages = ViewStack::new();

    pages.add_titled_with_icon(
        &home_page(state),
        Some(Page::Home.name()),
        tr("Home"),
        "go-home-symbolic",
    );
    let servers = pages.add_titled_with_icon(
        &servers_page(state),
        Some(Page::Servers.name()),
        tr("Servers"),
        "network-server-symbolic",
    );
    show_only_while_roblox_is_selected(&servers, state);
    #[cfg(windows)]
    pages.add_titled_with_icon(
        &crate::pages::presets::page(state),
        Some("presets"),
        tr("Presets"),
        "applications-graphics-symbolic",
    );
    pages.add_titled_with_icon(
        &settings_page(state),
        Some(Page::Settings.name()),
        tr("Settings"),
        "emblem-system-symbolic",
    );

    #[cfg(target_os = "linux")]
    add_downloads_page(&pages, state);

    pages
}

#[cfg(target_os = "linux")]
fn add_downloads_page(pages: &ViewStack, state: &AppState) {
    let page = pages.add_titled_with_icon(
        &crate::pages::downloads::downloads_page(state),
        Some(Page::Downloads.name()),
        tr("Downloads"),
        "folder-download-symbolic",
    );
    let show_while_useful = glib::clone!(
        #[weak]
        pages,
        #[weak]
        state,
        move || {
            let is_open = pages.visible_child_name().as_deref() == Some(Page::Downloads.name());
            page.set_visible(is_open || !state.transfer_name().is_empty());
        }
    );
    show_while_useful();
    pages.connect_visible_child_notify({
        let show_while_useful = show_while_useful.clone();
        move |_| show_while_useful()
    });
    state.connect_properties_notify(&["transfer-name"], move |_| show_while_useful());
}

fn window(app: &Application, state: &AppState, pages: &ViewStack) -> ApplicationWindow {
    let toolbar_view = ToolbarView::new();
    toolbar_view.add_top_bar(&bar(pages, state));
    toolbar_view.add_top_bar(&update_banner(state));
    #[cfg(windows)]
    {
        pages.set_enable_transitions(false);
        let update = glib::clone!(
            #[weak]
            pages,
            #[weak]
            state,
            #[weak]
            toolbar_view,
            move || {
                let artwork = pages.visible_child_name().as_deref() == Some("home")
                    && state.selected_client() == Client::Player;
                toolbar_view.set_extend_content_to_top_edge(artwork);
                if artwork {
                    toolbar_view.add_css_class("artwork");
                } else {
                    toolbar_view.remove_css_class("artwork");
                }
                let height = if artwork {
                    toolbar_view.top_bar_height()
                } else {
                    0
                };
                if state.home_header_height() != height {
                    state.set_home_header_height(height);
                }
            }
        );
        update();
        let change = update.clone();
        pages.connect_visible_child_notify(move |_| change());
        let change = update.clone();
        state.connect_selected_client_notify(move |_| change());
        toolbar_view.connect_top_bar_height_notify(move |_| update());
    }
    toolbar_view.set_content(Some(&workspace_slide(pages, state)));

    #[cfg(target_os = "linux")]
    toolbar_view.add_bottom_bar(&crate::components::download_bar::download_bar(
        state,
        glib::clone!(
            #[weak]
            pages,
            move || pages.set_visible_child_name(Page::Downloads.name())
        ),
    ));

    let backdrop = crate::shell::surface(&toolbar_view, state);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("ProBlox")
        .default_width(if cfg!(windows) { 1060 } else { 800 })
        .default_height(if cfg!(windows) { 700 } else { 600 })
        .hide_on_close(true)
        .content(&backdrop)
        .build();

    #[cfg(windows)]
    crate::shell::round_window(&window, &backdrop);
    show_errors_from(state, &window);

    window
}
