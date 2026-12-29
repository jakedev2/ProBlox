use crate::utils::files_under;
use anyhow::{Context, bail};
use std::ffi::c_void;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    ERROR_COMPRESSION_NOT_BENEFICIAL, ERROR_INVALID_FUNCTION, ERROR_OBJECT_NOT_EXTERNALLY_BACKED,
    ERROR_SHARING_VIOLATION,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_PROVIDER_COMPRESSION_XPRESS16K, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    WOF_PROVIDER_FILE,
};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{
    FILE_PROVIDER_CURRENT_VERSION, FILE_PROVIDER_EXTERNAL_INFO_V1, FSCTL_DELETE_EXTERNAL_BACKING,
    FSCTL_SET_EXTERNAL_BACKING, WOF_CURRENT_VERSION, WOF_EXTERNAL_INFO,
};

const COMPRESSED_MARKER: &str = "xylarblox-compressed";

#[repr(C)]
struct CompressionRequest {
    provider: WOF_EXTERNAL_INFO,
    file: FILE_PROVIDER_EXTERNAL_INFO_V1,
}

pub fn set(executable: &Path, compressed: bool) -> anyhow::Result<()> {
    let Some(version) = executable.parent() else {
        return Ok(());
    };
    let marker = version.join(COMPRESSED_MARKER);
    if marker.exists() == compressed {
        return Ok(());
    }
    for file in files_under(version)? {
        let changed = if compressed {
            compress(&file)
        } else {
            decompress(&file)
        };
        if let Err(error) = &changed
            && error.raw_os_error() == Some(ERROR_INVALID_FUNCTION as i32)
        {
            bail!(
                "The drive with Roblox on it can't compress files. Turn off \"Compress Roblox's files\"."
            );
        }
        changed.with_context(|| format!("Windows couldn't change {}", file.display()))?;
    }
    if compressed {
        fs::write(marker, "")?;
    } else {
        fs::remove_file(marker)?;
    }
    Ok(())
}

fn compress(path: &Path) -> io::Result<()> {
    let request = CompressionRequest {
        provider: WOF_EXTERNAL_INFO {
            Version: WOF_CURRENT_VERSION,
            Provider: WOF_PROVIDER_FILE,
        },
        file: FILE_PROVIDER_EXTERNAL_INFO_V1 {
            Version: FILE_PROVIDER_CURRENT_VERSION,
            Algorithm: FILE_PROVIDER_COMPRESSION_XPRESS16K,
            Flags: 0,
        },
    };
    open(path, false)
        .and_then(|file| control(&file, FSCTL_SET_EXTERNAL_BACKING, Some(&request)))
        .or_else(|error| {
            ignoring(
                error,
                &[ERROR_COMPRESSION_NOT_BENEFICIAL, ERROR_SHARING_VIOLATION],
            )
        })
}

fn decompress(path: &Path) -> io::Result<()> {
    open(path, true)
        .and_then(|file| control(&file, FSCTL_DELETE_EXTERNAL_BACKING, None))
        .or_else(|error| ignoring(error, &[ERROR_OBJECT_NOT_EXTERNALLY_BACKED]))
}

fn open(path: &Path, writable: bool) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(writable)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .open(path)
}

fn control(file: &File, code: u32, request: Option<&CompressionRequest>) -> io::Result<()> {
    let (input, input_size) = request.map_or((null(), 0), |request| {
        (
            (&raw const *request).cast::<c_void>(),
            size_of_val(request) as u32,
        )
    });
    let mut returned = 0;
    let succeeded = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            code,
            input,
            input_size,
            null_mut(),
            0,
            &mut returned,
            null_mut(),
        )
    } != 0;
    if succeeded {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn ignoring(error: io::Error, harmless: &[u32]) -> io::Result<()> {
    let is_harmless = error
        .raw_os_error()
        .is_some_and(|code| harmless.contains(&(code as u32)));
    if is_harmless { Ok(()) } else { Err(error) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::text::null_terminated;
    use windows_sys::Win32::Storage::FileSystem::GetCompressedFileSizeW;

    fn size_on_disk(file: &Path) -> u64 {
        let path = null_terminated(file);
        let mut high = 0;
        let low = unsafe { GetCompressedFileSizeW(path.as_ptr(), &mut high) };
        u64::from(high) << 32 | u64::from(low)
    }

    #[test]
    fn compresses_and_restores_without_changing_the_files() {
        let version = crate::backend::roblox::data_directory()
            .unwrap()
            .with_file_name(format!("xylarblox compression {}", std::process::id()));
        fs::create_dir_all(version.join("content")).unwrap();
        let executable = version.join("RobloxPlayerBeta.exe");
        let texture = version.join("content").join("texture.dat");
        let contents = b"ProBlox ".repeat(100_000);
        fs::write(&executable, &contents).unwrap();
        fs::write(&texture, &contents).unwrap();
        fs::write(version.join("tiny.txt"), "a").unwrap();

        for compressed in [true, true, false, false] {
            set(&executable, compressed).unwrap();
            for file in [&executable, &texture] {
                let is_smaller = size_on_disk(file) < contents.len() as u64;
                assert_eq!(is_smaller, compressed, "{}", file.display());
                assert_eq!(fs::read(file).unwrap(), contents);
            }
        }
        fs::remove_dir_all(version).unwrap();
    }
}
