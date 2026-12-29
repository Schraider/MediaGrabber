//! The few direct Windows calls: clipboard, opening things, stopping child processes.

use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
    TerminateJobObject,
};
use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GMEM_ZEROINIT, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, SW_SHOWNORMAL};

const CF_HDROP: u32 = 15;
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Opens a link or a folder with its default program.
pub fn open(target: &str) {
    let (verb, target) = (wide("open"), wide(target));
    // SAFETY: both strings are null-terminated and outlive the call.
    unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), target.as_ptr(), null(), null(), SW_SHOWNORMAL) };
}

/// Shows a file selected in Explorer.
pub fn reveal(file: &str) {
    let _ = Command::new("explorer").raw_arg(format!("/select,\"{}\"", file.replace('/', "\\"))).spawn();
}

/// Lets the already running app bring its window to the front.
pub fn allow_foreground(pid: u32) {
    // SAFETY: plain call without pointers.
    unsafe { AllowSetForegroundWindow(pid) };
}

fn global_data(data: &[u8]) -> Option<HANDLE> {
    // SAFETY: the block has data.len() bytes and is unlocked before it is handed over.
    unsafe {
        let handle = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, data.len());
        let target = GlobalLock(handle);
        if target.is_null() {
            return None;
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), target.cast(), data.len());
        GlobalUnlock(handle);
        Some(handle)
    }
}

/// Puts files on the clipboard; Ctrl+V pastes them in Explorer or Discord.
/// False when another program keeps the clipboard busy.
pub fn copy_files(files: &[String]) -> bool {
    // DROPFILES header (20 bytes, wide characters), then the paths, then an empty one
    let mut data: Vec<u8> = [20u32, 0, 0, 0, 1].iter().flat_map(|n| n.to_le_bytes()).collect();
    for file in files {
        let full = std::path::absolute(file).map_or_else(|_| file.clone(), |p| p.to_string_lossy().into_owned());
        data.extend(wide(&full).iter().flat_map(|c| c.to_le_bytes()));
    }
    data.extend([0, 0]);

    // SAFETY: the clipboard is closed on every path after it was opened, and it
    // takes ownership of the memory blocks given to it.
    unsafe {
        if !(0..20).any(|_| {
            let ok = OpenClipboard(null_mut()) != 0;
            if !ok {
                std::thread::sleep(Duration::from_millis(50));
            }
            ok
        }) {
            return false;
        }
        EmptyClipboard();
        let mut done = false;
        if let Some(files) = global_data(&data) {
            done = !SetClipboardData(CF_HDROP, files).is_null();
        }
        if let Some(copy) = global_data(&1u32.to_le_bytes()) {
            let format = RegisterClipboardFormatW(wide("Preferred DropEffect").as_ptr());
            SetClipboardData(format, copy);
        }
        CloseClipboard();
        done
    }
}

/// A group of processes that ends together, also when the app is closed or
/// crashes. gallery-dl.exe starts a second process, so killing one is not enough.
pub struct Job(HANDLE);

// SAFETY: a job handle can be used from any thread.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

impl Job {
    pub fn with(child: &Child) -> Option<Job> {
        // SAFETY: the structure is zeroed plain data of the size that is passed along.
        unsafe {
            let handle = CreateJobObjectW(null(), null());
            if handle.is_null() {
                return None;
            }
            let job = Job(handle);
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            (AssignProcessToJobObject(handle, child.as_raw_handle()) != 0).then_some(job)
        }
    }

    pub fn kill(&self) {
        // SAFETY: the handle stays valid until drop.
        unsafe { TerminateJobObject(self.0, 1) };
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: the handle is owned by this value.
        unsafe { CloseHandle(self.0) };
    }
}
