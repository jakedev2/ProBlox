use super::cores;
use super::installations::client_running_as;
use super::process_tuning::{PriorityClass, ProcessTuning, Speed};
use super::text::until_null;
use crate::state::Client;
use std::ffi::OsString;
use std::io;
use std::time::{Duration, SystemTime};
use windows_sys::Win32::Foundation::{
    CloseHandle, FILETIME, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    ABOVE_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, GetCurrentProcess,
    GetExitCodeProcess, GetProcessAffinityMask, GetProcessTimes, HIGH_PRIORITY_CLASS,
    MEMORY_PRIORITY_INFORMATION, MEMORY_PRIORITY_LOW, MEMORY_PRIORITY_NORMAL,
    NORMAL_PRIORITY_CLASS, OpenProcess, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
    PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION, PROCESS_SYNCHRONIZE,
    PROCESS_TERMINATE, ProcessMemoryPriority, ProcessPowerThrottling, SetPriorityClass,
    SetProcessAffinityMask, SetProcessInformation, TerminateProcess, WaitForSingleObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowThreadProcessId, IsWindowVisible, PostMessageW,
    WM_CLOSE,
};
use windows_sys::core::BOOL;

const INSTALLERS: [&str; 5] = [
    "RobloxPlayerInstaller.exe",
    "RobloxPlayerLauncher.exe",
    "RobloxStudioInstaller.exe",
    "RobloxStudioLauncherBeta.exe",
    "RobloxStudioLauncher.exe",
];
const FILE_TIME_UNITS_IN_A_SECOND: u64 = 10_000_000;
const SECONDS_FROM_1601_TO_1970: u64 = 11_644_473_600;

struct OwnedHandle(HANDLE);

unsafe impl Send for OwnedHandle {}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

fn open(process_id: u32, access: u32) -> Option<OwnedHandle> {
    let handle = unsafe { OpenProcess(access, 0, process_id) };
    (!handle.is_null()).then(|| OwnedHandle(handle))
}

pub struct RunningClient {
    pub client: Client,
    pub process_id: u32,
}

pub fn running_clients() -> io::Result<Vec<RunningClient>> {
    Ok(running_programs()?
        .into_iter()
        .filter_map(|(name, process_id)| {
            Some(RunningClient {
                client: client_running_as(name.to_str()?)?,
                process_id,
            })
        })
        .collect())
}

pub fn installer_is_running() -> bool {
    running_programs().is_ok_and(|programs| {
        programs.iter().any(|(name, _)| {
            INSTALLERS
                .iter()
                .any(|installer| name.eq_ignore_ascii_case(installer))
        })
    })
}

fn running_programs() -> io::Result<Vec<(OsString, u32)>> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let snapshot = OwnedHandle(snapshot);
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    let mut found = Vec::new();
    let mut has_entry = unsafe { Process32FirstW(snapshot.0, &mut entry) } != 0;
    while has_entry {
        found.push((until_null(&entry.szExeFile), entry.th32ProcessID));
        has_entry = unsafe { Process32NextW(snapshot.0, &mut entry) } != 0;
    }
    Ok(found)
}

pub struct RobloxProcess {
    id: u32,
    watched: OwnedHandle,
    adjustable: Option<OwnedHandle>,
    usable_cores: Option<usize>,
    applied: Option<(ProcessTuning, bool)>,
}

impl RobloxProcess {
    pub fn open(process_id: u32) -> Option<Self> {
        let watched = open(
            process_id,
            PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
        )?;
        let adjustable = open(
            process_id,
            PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION,
        );
        Some(Self {
            usable_cores: usable_cores(&watched),
            id: process_id,
            watched,
            adjustable,
            applied: Some((ProcessTuning::UNTOUCHED, false)),
        })
    }

    pub fn started_at(&self) -> SystemTime {
        let mut times = [FILETIME::default(); 4];
        let [created, exited, kernel, user] = &mut times;
        let known = unsafe { GetProcessTimes(self.watched.0, created, exited, kernel, user) } != 0;
        if known {
            system_time(*created)
        } else {
            SystemTime::now()
        }
    }

    pub fn wait_for_exit(&self, patience: Duration) -> Option<u32> {
        let waited = unsafe { WaitForSingleObject(self.watched.0, patience.as_millis() as u32) };
        if waited != WAIT_OBJECT_0 {
            return None;
        }
        let mut exit_code = 0;
        unsafe { GetExitCodeProcess(self.watched.0, &mut exit_code) };
        Some(exit_code)
    }

    pub fn tune(&mut self, tuning: ProcessTuning) -> io::Result<()> {
        let is_focused = foreground_process() == Some(self.id);
        let wanted = (tuning, tuning.rests(is_focused));
        if self.applied == Some(wanted) {
            return Ok(());
        }
        let Some(process) = &self.adjustable else {
            return Err(io::ErrorKind::PermissionDenied.into());
        };
        self.applied = None;
        let memory = MEMORY_PRIORITY_INFORMATION {
            MemoryPriority: if tuning.rests(is_focused) {
                MEMORY_PRIORITY_LOW
            } else {
                MEMORY_PRIORITY_NORMAL
            },
        };
        unsafe {
            succeeded(SetPriorityClass(
                process.0,
                priority_flag(tuning.priority_class(is_focused)),
            ))?;
            succeeded(SetProcessInformation(
                process.0,
                ProcessMemoryPriority,
                (&raw const memory).cast(),
                size_of_val(&memory) as u32,
            ))?;
        }
        set_speed(process.0, tuning.speed(is_focused))?;
        if let Some(available) = self.usable_cores {
            let cores = cores::fastest(&cores::threads(), available, tuning.core_limit);
            succeeded(unsafe { SetProcessAffinityMask(process.0, cores) })?;
        }
        self.applied = Some(wanted);
        Ok(())
    }
}

pub fn make_room_for_roblox(roblox_is_open: bool) {
    let (priority, speed) = if roblox_is_open {
        (PriorityClass::BelowNormal, Speed::Efficient)
    } else {
        (PriorityClass::Normal, Speed::ChosenByWindows)
    };
    let changed = unsafe {
        succeeded(SetPriorityClass(
            GetCurrentProcess(),
            priority_flag(priority),
        ))
        .and_then(|()| set_speed(GetCurrentProcess(), speed))
    };
    if let Err(error) = changed {
        eprintln!("XylarBlox kept its own priority: {error}");
    }
}

fn set_speed(process: HANDLE, speed: Speed) -> io::Result<()> {
    let limits = PROCESS_POWER_THROTTLING_EXECUTION_SPEED;
    let (controlled, limited) = match speed {
        Speed::ChosenByWindows => (0, 0),
        Speed::Full => (limits, 0),
        Speed::Efficient => (limits, limits),
    };
    let throttling = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: controlled,
        StateMask: limited,
    };
    succeeded(unsafe {
        SetProcessInformation(
            process,
            ProcessPowerThrottling,
            (&raw const throttling).cast(),
            size_of_val(&throttling) as u32,
        )
    })
}

pub fn ask_to_close(process_id: u32) {
    unsafe { EnumWindows(Some(close_window_of), process_id as LPARAM) };
}

pub fn end(process_id: u32) -> io::Result<()> {
    let process = open(process_id, PROCESS_TERMINATE).ok_or_else(io::Error::last_os_error)?;
    succeeded(unsafe { TerminateProcess(process.0, 1) })
}

unsafe extern "system" fn close_window_of(window: HWND, process_id: LPARAM) -> BOOL {
    if owner_of(window) == Some(process_id as u32) && unsafe { IsWindowVisible(window) } != 0 {
        unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
    }
    1
}

pub fn has_visible_window(process_id: u32) -> bool {
    let mut search = WindowSearch {
        process_id,
        found: false,
    };
    unsafe { EnumWindows(Some(find_visible_window), &raw mut search as LPARAM) };
    search.found
}

struct WindowSearch {
    process_id: u32,
    found: bool,
}

unsafe extern "system" fn find_visible_window(window: HWND, search: LPARAM) -> BOOL {
    let search = unsafe { &mut *(search as *mut WindowSearch) };
    search.found =
        owner_of(window) == Some(search.process_id) && unsafe { IsWindowVisible(window) } != 0;
    BOOL::from(!search.found)
}

fn foreground_process() -> Option<u32> {
    owner_of(unsafe { GetForegroundWindow() })
}

fn owner_of(window: HWND) -> Option<u32> {
    let mut process_id = 0;
    unsafe { GetWindowThreadProcessId(window, &mut process_id) };
    (process_id != 0).then_some(process_id)
}

fn usable_cores(process: &OwnedHandle) -> Option<usize> {
    let mut allowed = 0;
    let mut present = 0;
    let known = unsafe { GetProcessAffinityMask(process.0, &mut allowed, &mut present) } != 0;
    (known && allowed != 0).then_some(allowed)
}

pub fn priority_flag(priority: PriorityClass) -> u32 {
    match priority {
        PriorityClass::BelowNormal => BELOW_NORMAL_PRIORITY_CLASS,
        PriorityClass::Normal => NORMAL_PRIORITY_CLASS,
        PriorityClass::AboveNormal => ABOVE_NORMAL_PRIORITY_CLASS,
        PriorityClass::High => HIGH_PRIORITY_CLASS,
    }
}

fn system_time(time: FILETIME) -> SystemTime {
    let units = u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime);
    let since_1970 =
        (units / FILE_TIME_UNITS_IN_A_SECOND).saturating_sub(SECONDS_FROM_1601_TO_1970);
    SystemTime::UNIX_EPOCH + Duration::from_secs(since_1970)
}

fn succeeded(result: BOOL) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ProcessPriority;
    use std::path::PathBuf;
    use std::process::{Child, Command};
    use windows_sys::Win32::System::Threading::GetPriorityClass;

    struct FakeRoblox {
        folder: PathBuf,
        child: Child,
    }

    impl FakeRoblox {
        fn start() -> Self {
            let folder =
                std::env::temp_dir().join(format!("xylarblox-process-{}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            let executable = folder.join("RobloxPlayerBeta.exe");
            let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
            std::fs::copy(windows.join("System32").join("ping.exe"), &executable).unwrap();
            let child = Command::new(&executable)
                .args(["-n", "60", "127.0.0.1"])
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap();
            Self { folder, child }
        }
    }

    impl Drop for FakeRoblox {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }

    #[test]
    fn a_failed_tuning_attempt_is_not_cached_as_successful() {
        let mut process = RobloxProcess::open(std::process::id()).unwrap();
        process.adjustable = None;
        let tuning = ProcessTuning {
            full_speed: true,
            ..ProcessTuning::default()
        };
        assert!(process.tune(tuning).is_err());
        assert!(process.tune(tuning).is_err());
    }

    #[test]
    fn finds_tunes_and_ends_a_running_client() {
        let roblox = FakeRoblox::start();
        let id = roblox.child.id();
        assert!(
            running_clients()
                .unwrap()
                .iter()
                .any(|found| found.process_id == id && found.client == Client::Player)
        );

        let mut process = RobloxProcess::open(id).unwrap();
        let age = process.started_at().elapsed().unwrap_or_default();
        assert!(age < Duration::from_secs(30), "{age:?}");
        assert!(!has_visible_window(id));
        assert_eq!(process.wait_for_exit(Duration::from_millis(10)), None);

        process
            .tune(ProcessTuning {
                priority: ProcessPriority::AboveNormal,
                saves_power_in_background: true,
                core_limit: 1,
                full_speed: true,
            })
            .unwrap();
        assert_eq!(
            unsafe { GetPriorityClass(process.watched.0) },
            BELOW_NORMAL_PRIORITY_CLASS
        );
        assert_eq!(usable_cores(&process.watched).unwrap().count_ones(), 1);

        process.tune(ProcessTuning::default()).unwrap();
        assert_eq!(
            unsafe { GetPriorityClass(process.watched.0) },
            NORMAL_PRIORITY_CLASS
        );
        assert_eq!(usable_cores(&process.watched), process.usable_cores);

        end(id).unwrap();
        assert_eq!(process.wait_for_exit(Duration::from_secs(10)), Some(1));
    }
}
