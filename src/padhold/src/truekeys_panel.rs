use std::{
    ffi::c_void,
    ptr::null_mut,
    sync::atomic::{AtomicUsize, Ordering},
};

static EVENT: AtomicUsize = AtomicUsize::new(0);
static SIGNALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
    fn CreateEventW(attrs: *mut c_void, manual: i32, initial: i32, name: *const u16)
        -> *mut c_void;
    fn SetEvent(event: *mut c_void) -> i32;
    fn ResetEvent(event: *mut c_void) -> i32;
}

pub fn initialize() -> bool {
    if EVENT.load(Ordering::Acquire) != 0 {
        return true;
    }
    unsafe {
        let name: Vec<u16> = format!(r"Local\JaviMap.InputOwned.v2.{}", GetCurrentProcessId())
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let handle = CreateEventW(null_mut(), 1, 0, name.as_ptr());
        if handle.is_null() {
            return false;
        }
        EVENT.store(handle as usize, Ordering::Release);
        true
    }
}

pub fn set(open: bool) {
    let handle = EVENT.load(Ordering::Acquire) as *mut c_void;
    if !handle.is_null() && SIGNALLED.swap(open, Ordering::AcqRel) != open {
        unsafe {
            if open {
                SetEvent(handle);
            } else {
                ResetEvent(handle);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
        fn WaitForSingleObject(handle: *mut c_void, timeout: u32) -> u32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    #[test]
    fn event_tracks_panel_without_a_truekeys_process() {
        assert!(initialize());
        unsafe {
            let name: Vec<u16> = format!(r"Local\JaviMap.InputOwned.v2.{}", GetCurrentProcessId())
                .encode_utf16()
                .chain(Some(0))
                .collect();
            let reader = OpenEventW(0x00100000, 0, name.as_ptr());
            assert!(!reader.is_null());
            set(false);
            assert_eq!(WaitForSingleObject(reader, 0), 258);
            set(true);
            assert_eq!(WaitForSingleObject(reader, 0), 0);
            set(false);
            assert_eq!(WaitForSingleObject(reader, 0), 258);
            CloseHandle(reader);
        }
    }
}
