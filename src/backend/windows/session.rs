use super::background::run_quietly;
use super::process::{self, RobloxProcess, RunningClient};
use super::process_tuning::{PriorityClass, ProcessTuning, is_crash};
use super::{cache, live_log, mods, player_log, power_plan, roblox, tuning};
use crate::state::{AppState, Client};
use gtk::glib;
use std::cell::Cell;
use std::fs::File;
use std::io::{Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const LOOK_FOR_ROBLOX_EVERY: Duration = Duration::from_secs(2);
const CHECK_RUNNING_ROBLOX_EVERY: Duration = Duration::from_secs(1);
const LOOK_FOR_INSTALLATIONS_EVERY: Duration = Duration::from_secs(10);
const PATIENCE_FOR_THE_FIRST_WINDOW: Duration = Duration::from_secs(60);
const CHECKS_BEFORE_A_HIDDEN_WINDOW_COUNTS_AS_CLOSED: u32 = 3;
const FRESHLY_STARTED: Duration = Duration::from_secs(60);
const FORCE_STOP_DELAY: Duration = Duration::from_secs(10);
const COUNT_PLAYTIME_EVERY: Duration = Duration::from_secs(60);
const PROPERTIES_THAT_DECIDE_PROCESS_TUNING: [&str; 4] = [
    "performance-boost",
    "process-priority",
    "save-power-in-background",
    "cpu-core-limit",
];

static WATCH: Mutex<Watch> = Mutex::new(Watch::new());

thread_local! {
    static COUNTED_UNTIL: Cell<Option<Instant>> = const { Cell::new(None) };
}

struct Watch {
    tuning: ProcessTuning,
    expected: Option<Expected>,
    process_id: Option<u32>,
}

#[derive(Clone, Copy)]
struct Expected {
    client: Client,
    since: Instant,
}

impl Watch {
    const fn new() -> Self {
        Self {
            tuning: ProcessTuning::UNTOUCHED,
            expected: None,
            process_id: None,
        }
    }
}

fn watch() -> MutexGuard<'static, Watch> {
    WATCH.lock().unwrap_or_else(PoisonError::into_inner)
}

enum Event {
    Opened(Client),
    LogFound(File, Arc<AtomicBool>),
    Closed { crashed: bool, has_exited: bool },
    NeverOpened(Client),
    InstallationsChanged,
    TuningFailed(String),
}

type Events = async_channel::Sender<Event>;

pub fn initialize(state: &AppState) {
    state.follow_properties(&PROPERTIES_THAT_DECIDE_PROCESS_TUNING, |state| {
        watch().tuning = ProcessTuning {
            priority: state.process_priority(),
            saves_power_in_background: state.save_power_in_background(),
            core_limit: state.cpu_core_limit(),
            full_speed: state.performance_boost(),
        };
    });
    give_back_power_plan(state);

    let (events, received_events) = async_channel::unbounded();
    std::thread::spawn(move || Watcher::new(events).run());
    glib::spawn_future_local(glib::clone!(
        #[strong]
        state,
        async move {
            while let Ok(event) = received_events.recv().await {
                handle(&state, event);
            }
        }
    ));
    glib::timeout_add_local(
        COUNT_PLAYTIME_EVERY,
        glib::clone!(
            #[strong]
            state,
            move || {
                count_playtime(&state);
                glib::ControlFlow::Continue
            }
        ),
    );
}

pub fn expect(state: &AppState, client: Client) {
    watch().expected = Some(Expected {
        client,
        since: Instant::now(),
    });
    state.set_roblox_graphics_started(false);
    state.set_running_client(client);
    state.set_running(true);
}

pub fn priority_at_start() -> PriorityClass {
    watch().tuning.priority_class(true)
}

pub(super) fn watched_process_id() -> Option<u32> {
    watch().process_id
}

pub fn leave(state: &AppState) {
    count_playtime(state);
    give_back_power_plan(state);
}

fn hold_fastest_power_plan(state: &AppState) {
    if state.fastest_power_plan()
        && let Err(error) = power_plan::hold_fastest()
    {
        state.append_log(&format!("The power plan stays as it was: {error:#}\n"));
    }
}

fn give_back_power_plan(state: &AppState) {
    if let Err(error) = power_plan::release() {
        state.append_log(&format!(
            "The power plan didn't go back to what it was: {error:#}\n"
        ));
    }
}

pub fn stop(state: &AppState) {
    if !state.running() || state.stopping() {
        return;
    }
    let Some(process_id) = watch().process_id else {
        return;
    };
    state.set_stopping(true);
    process::ask_to_close(process_id);
    let state = state.clone();
    glib::timeout_add_local_once(FORCE_STOP_DELAY, move || {
        if watch().process_id != Some(process_id) {
            return;
        }
        if let Err(error) = process::end(process_id) {
            state.set_stopping(false);
            state.report_error(&format!("Roblox didn't close: {error}"));
        }
    });
}

fn handle(state: &AppState, event: Event) {
    match event {
        Event::Opened(client) => {
            state.set_running_client(client);
            state.set_running(true);
            state.set_roblox_graphics_started(true);
            COUNTED_UNTIL.set((client == Client::Player).then(Instant::now));
            process::make_room_for_roblox(true);
            hold_fastest_power_plan(state);
        }
        Event::LogFound(log, writer_finished) => live_log::follow(state, log, writer_finished),
        Event::Closed {
            crashed,
            has_exited,
        } => finish(state, crashed && !state.stopping(), has_exited),
        Event::NeverOpened(client) => {
            stop_showing_as_running(state);
            state.report_error(&format!(
                "{} didn't open. Start it once from the Windows Start menu to see what it says.",
                client.name()
            ));
        }
        Event::InstallationsChanged => {
            super::refresh(state);
            tuning::apply_quietly(state);
        }
        Event::TuningFailed(problem) => {
            state.append_log(&format!(
                "Roblox keeps the speed Windows gave it: {problem}\n"
            ));
        }
    }
}

fn finish(state: &AppState, crashed: bool, has_exited: bool) {
    leave(state);
    COUNTED_UNTIL.set(None);
    process::make_room_for_roblox(false);
    if state.running_client() == Client::Player {
        let set_aside = mods::finish_session(crashed);
        if !set_aside.is_empty() {
            state.report_error(&format!(
                "Roblox crashed right after you added mods, so these are switched off for now: {}. Settings lets you switch them back on.",
                set_aside.join(", ")
            ));
        }
        if has_exited && state.clear_traces_after_playing() {
            clear_traces(state);
        }
    }
    stop_showing_as_running(state);
    super::refresh(state);
    tuning::apply_quietly(state);
}

fn stop_showing_as_running(state: &AppState) {
    state.set_stopping(false);
    state.set_running(false);
    state.set_roblox_graphics_started(false);
}

fn clear_traces(state: &AppState) {
    let state = state.clone();
    run_quietly(cache::remove_traces, move |removed| {
        if let Err(error) = removed {
            state.report_error(&format!(
                "Some of Roblox's files are still there: {error:#}"
            ));
        }
    });
}

fn count_playtime(state: &AppState) {
    let Some(counted_until) = COUNTED_UNTIL.get() else {
        return;
    };
    let seconds = counted_until.elapsed().as_secs();
    COUNTED_UNTIL.set(Some(counted_until + Duration::from_secs(seconds)));
    state.set_playtime_seconds(state.playtime_seconds() + seconds);
}

struct Watcher {
    events: Events,
    installations: [Option<PathBuf>; 2],
    looked_for_installations_at: Instant,
    log_in_background: Option<(PathBuf, u64)>,
}

impl Watcher {
    fn new(events: Events) -> Self {
        Self {
            events,
            installations: Client::ALL.map(roblox::executable),
            looked_for_installations_at: Instant::now(),
            log_in_background: None,
        }
    }

    fn run(mut self) {
        loop {
            match self.open_client() {
                Some((running, process)) => self.follow(running, process),
                None => {
                    self.give_up_on_a_client_that_never_opened();
                    self.look_for_installations();
                    std::thread::sleep(LOOK_FOR_ROBLOX_EVERY);
                }
            }
            if self.events.is_closed() {
                return;
            }
        }
    }

    fn send(&self, event: Event) {
        let _ = self.events.send_blocking(event);
    }

    fn open_client(&mut self) -> Option<(RunningClient, RobloxProcess)> {
        let running = process::running_clients().ok()?;
        let expected = watch().expected.map(|expected| expected.client);
        find_client(running, expected, |running| {
            if process::has_visible_window(running.process_id) {
                return RobloxProcess::open(running.process_id);
            }
            if running.client == Client::Player && expected.is_none() {
                self.log_in_background = newest_log(running.process_id, Client::Player)
                    .and_then(|log| Some((log.clone(), log.metadata().ok()?.len())));
            }
            None
        })
    }

    fn give_up_on_a_client_that_never_opened(&self) {
        let mut watch = watch();
        let Some(expected) = &mut watch.expected else {
            return;
        };
        if process::installer_is_running() {
            expected.since = Instant::now();
        } else if expected.since.elapsed() > PATIENCE_FOR_THE_FIRST_WINDOW {
            let client = expected.client;
            watch.expected = None;
            drop(watch);
            self.send(Event::NeverOpened(client));
        }
    }

    fn look_for_installations(&mut self) {
        if self.looked_for_installations_at.elapsed() < LOOK_FOR_INSTALLATIONS_EVERY {
            return;
        }
        self.looked_for_installations_at = Instant::now();
        let installations = Client::ALL.map(roblox::executable);
        if installations != self.installations {
            self.installations = installations;
            self.send(Event::InstallationsChanged);
        }
    }

    fn follow(&mut self, running: RunningClient, mut process: RobloxProcess) {
        let RunningClient { client, process_id } = running;
        {
            let mut watch = watch();
            if watch
                .expected
                .is_some_and(|pending| pending.client != client)
            {
                return;
            }
            watch.expected = None;
            watch.process_id = Some(process_id);
        }
        self.send(Event::Opened(client));

        let log_finished = Arc::new(AtomicBool::new(false));
        let mut log_is_followed = false;
        let mut reported_tuning_problem = false;
        let mut hidden_checks = 0;
        let exit_code = loop {
            if !log_is_followed && let Some(log) = self.open_log(&process, client) {
                self.send(Event::LogFound(log, log_finished.clone()));
                log_is_followed = true;
            }
            if client == Client::Player {
                let wanted = watch().tuning;
                if let Err(error) = process.tune(wanted)
                    && !reported_tuning_problem
                {
                    reported_tuning_problem = true;
                    self.send(Event::TuningFailed(error.to_string()));
                }
            }
            if let Some(exit_code) = process.wait_for_exit(CHECK_RUNNING_ROBLOX_EVERY) {
                break Some(exit_code);
            }
            hidden_checks = if process::has_visible_window(process_id) {
                0
            } else {
                hidden_checks + 1
            };
            if hidden_checks >= CHECKS_BEFORE_A_HIDDEN_WINDOW_COUNTS_AS_CLOSED {
                break None;
            }
        };

        log_finished.store(true, Ordering::Release);
        self.log_in_background = None;
        watch().process_id = None;
        self.send(Event::Closed {
            crashed: exit_code.is_some_and(is_crash),
            has_exited: exit_code.is_some(),
        });
    }

    fn open_log(&self, process: &RobloxProcess, client: Client) -> Option<File> {
        let logs = cache::logs_directory()?;
        let path = player_log::newest_since(&logs, client, process.started_at())?;
        let mut log = File::open(&path).ok()?;
        let was_running_before = process
            .started_at()
            .elapsed()
            .is_ok_and(|age| age > FRESHLY_STARTED);
        let start = match &self.log_in_background {
            Some((seen, length)) if *seen == path => SeekFrom::Start(*length),
            _ if was_running_before => SeekFrom::End(0),
            _ => SeekFrom::Start(0),
        };
        log.seek(start).ok()?;
        Some(log)
    }
}

fn find_client<T>(
    running: Vec<RunningClient>,
    expected: Option<Client>,
    mut open: impl FnMut(&RunningClient) -> Option<T>,
) -> Option<(RunningClient, T)> {
    running
        .into_iter()
        .filter(|running| expected.is_none_or(|client| client == running.client))
        .find_map(|running| open(&running).map(|process| (running, process)))
}

fn newest_log(process_id: u32, client: Client) -> Option<PathBuf> {
    let process = RobloxProcess::open(process_id)?;
    player_log::newest_since(&cache::logs_directory()?, client, process.started_at())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(process_id: u32) -> RunningClient {
        RunningClient {
            client: Client::Player,
            process_id,
        }
    }

    #[test]
    fn an_open_player_does_not_complete_a_studio_launch() {
        assert!(find_client(vec![player(1)], Some(Client::Studio), |_| Some(())).is_none());
        assert!(find_client(vec![player(1)], None, |_| Some(())).is_some());
    }

    #[test]
    fn inaccessible_processes_do_not_block_other_windows_or_the_launch_timeout() {
        let open = |running: &RunningClient| (running.process_id == 2).then_some(());
        let expected = Some(Client::Player);
        assert!(find_client(vec![player(1)], expected, open).is_none());
        let (found, _) = find_client(vec![player(1), player(2)], expected, open).unwrap();
        assert_eq!(found.process_id, 2);
    }
}
