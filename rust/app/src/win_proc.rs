//! Native Windows ancestor process command-line lookup without spawning PowerShell.

#[cfg(windows)]
mod imp {
    use std::mem::{size_of, zeroed};
    use windows_sys::Wdk::System::Threading::{
        NtQueryInformationProcess, ProcessCommandLineInformation,
    };
    use windows_sys::Win32::Foundation::{
        CloseHandle, HANDLE, INVALID_HANDLE_VALUE, UNICODE_STRING,
    };
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    struct HandleGuard(HANDLE);
    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                // SAFETY: `self.0` is an owned Win32 handle opened by this module.
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }

    fn find_parent_pid(target_pid: u32) -> Option<u32> {
        // SAFETY: `TH32CS_SNAPPROCESS` with pid 0 takes a valid system-wide process snapshot.
        let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return None;
        }
        let _guard = HandleGuard(snap);

        // SAFETY: `PROCESSENTRY32W` is a plain C struct; `dwSize` is initialized before use.
        let mut entry: PROCESSENTRY32W = unsafe { zeroed() };
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        // SAFETY: `snap` is a valid snapshot handle and `entry` has `dwSize` set.
        let mut ok = unsafe { Process32FirstW(snap, &mut entry) };
        while ok != 0 {
            if entry.th32ProcessID == target_pid {
                return (entry.th32ParentProcessID > 1).then_some(entry.th32ParentProcessID);
            }
            // SAFETY: `snap` and `entry` remain valid across iterations.
            ok = unsafe { Process32NextW(snap, &mut entry) };
        }
        None
    }

    fn read_process_command_line(pid: u32) -> Option<String> {
        // SAFETY: `OpenProcess` with `PROCESS_QUERY_LIMITED_INFORMATION` is safe for any PID.
        let proc_handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if proc_handle.is_null() {
            return None;
        }
        let _guard = HandleGuard(proc_handle);

        let mut needed: u32 = 0;
        // SAFETY: Querying required buffer size with null output buffer is standard Win32 pattern.
        let _ = unsafe {
            NtQueryInformationProcess(
                proc_handle,
                ProcessCommandLineInformation,
                std::ptr::null_mut(),
                0,
                &mut needed,
            )
        };
        if needed < size_of::<UNICODE_STRING>() as u32 || needed > 1024 * 1024 {
            return None;
        }

        let mut buf = vec![0u8; needed as usize];
        let mut ret_len: u32 = 0;
        // SAFETY: `buf` is at least `needed` bytes and properly aligned for reading `UNICODE_STRING`.
        let status = unsafe {
            NtQueryInformationProcess(
                proc_handle,
                ProcessCommandLineInformation,
                buf.as_mut_ptr().cast(),
                needed,
                &mut ret_len,
            )
        };
        if status < 0 {
            return None;
        }

        // SAFETY: `NtQueryInformationProcess` succeeded and wrote a `UNICODE_STRING` at `buf[0..]`.
        let ustr = unsafe { std::ptr::read_unaligned(buf.as_ptr().cast::<UNICODE_STRING>()) };
        let byte_len = ustr.Length as usize;
        if byte_len == 0 || ustr.Buffer.is_null() {
            return None;
        }
        let buf_start = buf.as_ptr() as usize;
        let buf_end = buf_start + buf.len();
        let str_ptr = ustr.Buffer as usize;
        if str_ptr < buf_start || str_ptr.saturating_add(byte_len) > buf_end {
            return None;
        }
        let offset = str_ptr - buf_start;
        let word_count = byte_len / 2;
        let mut words = Vec::with_capacity(word_count);
        for i in 0..word_count {
            let lo = buf[offset + i * 2];
            let hi = buf[offset + i * 2 + 1];
            words.push(u16::from_le_bytes([lo, hi]));
        }
        Some(String::from_utf16_lossy(&words).trim().to_string())
    }

    pub fn read_ancestor_command_lines(current_pid: u32) -> Vec<String> {
        let mut out = Vec::with_capacity(2);
        let Some(ppid) = find_parent_pid(current_pid) else {
            return out;
        };
        if let Some(parent_cmd) = read_process_command_line(ppid)
            && !parent_cmd.is_empty()
        {
            out.push(parent_cmd);
        }
        if let Some(gpid) = find_parent_pid(ppid)
            && let Some(grand_cmd) = read_process_command_line(gpid)
            && !grand_cmd.is_empty()
        {
            out.push(grand_cmd);
        }
        out
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn read_ancestor_command_lines(_current_pid: u32) -> Vec<String> {
        Vec::new()
    }
}

pub use imp::read_ancestor_command_lines;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_ancestor_command_lines_native() {
        let cmds = read_ancestor_command_lines(std::process::id());
        assert!(!cmds.is_empty(), "expected at least parent command line");
    }
}
