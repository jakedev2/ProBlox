use crate::backend::registry::{self, HKEY_LOCAL_MACHINE};
use crate::backend::text::until_null;
use crate::backend::{cache, player_log, roblox};
use crate::state::{AppState, Client};
use std::fmt::Write;
use std::path::PathBuf;
use std::ptr::null;
use std::time::SystemTime;
use windows_sys::Win32::Graphics::Gdi::{DISPLAY_DEVICEW, EnumDisplayDevicesW};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

const WINDOWS_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
const PROCESSOR_KEY: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";
const BYTES_IN_A_MEBIBYTE: u64 = 1024 * 1024;

pub fn xylarblox_section(state: &AppState) -> String {
    let mut report = String::new();
    let _ = writeln!(report, "ProBlox {}", env!("CARGO_PKG_VERSION"));
    for client in Client::ALL {
        let version = state.version_of(client);
        let version = if version.is_empty() {
            "not installed"
        } else {
            &version
        };
        let _ = writeln!(report, "{}: {version}", client.name());
        for executable in roblox::executables(client) {
            let folder = executable.parent().and_then(|folder| folder.file_name());
            let _ = writeln!(report, "  {}", folder.unwrap_or_default().display());
        }
    }
    report
}

pub fn hardware_section() -> String {
    let mut report = String::new();
    let threads = std::thread::available_parallelism().map_or(0, |threads| threads.get());
    let _ = writeln!(
        report,
        "OS: {} {} (build {})",
        registry_text(WINDOWS_KEY, "ProductName"),
        registry_text(WINDOWS_KEY, "DisplayVersion"),
        registry_text(WINDOWS_KEY, "CurrentBuild"),
    );
    let _ = writeln!(
        report,
        "CPU: {} ({threads} threads)",
        registry_text(PROCESSOR_KEY, "ProcessorNameString").trim()
    );
    let _ = writeln!(report, "Memory: {} MiB", total_memory_mib());
    for gpu in gpus() {
        let _ = writeln!(report, "GPU: {gpu}");
    }
    report
}

pub fn environment_section() -> String {
    String::new()
}

pub fn log_file() -> PathBuf {
    cache::logs_directory()
        .and_then(|logs| player_log::newest_since(&logs, Client::Player, SystemTime::UNIX_EPOCH))
        .unwrap_or_default()
}

fn registry_text(key: &str, value: &str) -> String {
    registry::text(HKEY_LOCAL_MACHINE, key, value).map_or_else(
        || "unknown".to_owned(),
        |text| text.to_string_lossy().into_owned(),
    )
}

fn total_memory_mib() -> u64 {
    let mut memory = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    unsafe { GlobalMemoryStatusEx(&mut memory) };
    memory.ullTotalPhys / BYTES_IN_A_MEBIBYTE
}

fn gpus() -> Vec<String> {
    let mut gpus = Vec::new();
    for index in 0.. {
        let mut device = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        if unsafe { EnumDisplayDevicesW(null(), index, &mut device, 0) } == 0 {
            break;
        }
        gpus.push(
            until_null(&device.DeviceString)
                .to_string_lossy()
                .into_owned(),
        );
    }
    gpus.sort();
    gpus.dedup();
    gpus
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_system_the_processor_and_the_memory() {
        let report = hardware_section();
        assert!(report.contains("OS: Windows"), "{report}");
        assert!(!report.contains("unknown"), "{report}");
        assert!(total_memory_mib() > 512);
    }
}
