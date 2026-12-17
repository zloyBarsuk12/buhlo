use std::{
    fs::{File, OpenOptions},
    io,
    os::windows::{
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    process::{Child, ChildStdin, Command, ExitStatus, Output, Stdio},
    sync::{Mutex, MutexGuard},
};
use windows::Win32::{
    Foundation::{
        DUPLICATE_SAME_ACCESS, DuplicateHandle, ERROR_SHARING_VIOLATION, HANDLE,
        HANDLE_FLAG_INHERIT, HANDLE_FLAGS, SetHandleInformation,
    },
    System::Threading::GetCurrentProcess,
};

// Serialize CreateProcessW calls across the launcher so piped-stdio probes
// (`bInheritHandles = TRUE`) can never inherit temporary runner lease handles.
static SPAWN_LOCK: Mutex<()> = Mutex::new(());

fn lock_spawn() -> MutexGuard<'static, ()> {
    SPAWN_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

// LockFileEx byte locks belong to the parent process. A deny-share open,
// in contrast, remains exclusive until the last handle to that open closes.
pub(crate) fn configure(options: &mut OpenOptions) {
    options.share_mode(0);
}

pub(crate) fn ensure_non_inheritable(file: &File) -> io::Result<()> {
    // SAFETY: `file` owns a live Win32 handle; clearing HANDLE_FLAG_INHERIT keeps
    // the parent's `share_mode(0)` lock invisible to unrelated child spawns.
    unsafe {
        SetHandleInformation(
            HANDLE(file.as_raw_handle()),
            HANDLE_FLAG_INHERIT.0,
            HANDLE_FLAGS(0),
        )?;
    }
    Ok(())
}

pub(crate) fn busy(error: &io::Error) -> bool {
    error.raw_os_error() == Some(ERROR_SHARING_VIOLATION.0 as i32)
}

fn inheritable(file: &File) -> io::Result<OwnedHandle> {
    ensure_non_inheritable(file)?;
    let mut duplicate = HANDLE::default();
    // SAFETY: the source is borrowed for the entire call. DuplicateHandle
    // creates a distinct handle owned exclusively by the returned value.
    unsafe {
        let current = GetCurrentProcess();
        DuplicateHandle(
            current,
            HANDLE(file.as_raw_handle()),
            current,
            &mut duplicate,
            0,
            true,
            DUPLICATE_SAME_ACCESS,
        )?;
        Ok(OwnedHandle::from_raw_handle(duplicate.0))
    }
}

pub(crate) fn spawn_child(command: &mut Command) -> io::Result<Child> {
    let _guard = lock_spawn();
    command.spawn()
}

pub(crate) fn spawn_status(command: &mut Command) -> io::Result<ExitStatus> {
    spawn_child(command)?.wait()
}

pub(crate) fn spawn_output(command: &mut Command) -> io::Result<Output> {
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    spawn_child(command)?.wait_with_output()
}

pub(crate) fn spawn<'a>(
    mut command: Command,
    files: impl Iterator<Item = &'a File>,
) -> io::Result<(Child, Option<ChildStdin>)> {
    // Only the duplicate handles are inheritable, and only while holding SPAWN_LOCK
    // across CreateProcessW so concurrent background commands never inherit them.
    let _guard = lock_spawn();
    let handles = files.map(inheritable).collect::<io::Result<Vec<_>>>()?;
    let result = command.spawn();
    drop(handles);
    drop(_guard);
    Ok((result?, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::GetHandleInformation;

    #[test]
    fn lock_files_remain_non_inheritable_and_serialized_spawns_do_not_leak_handles() {
        let dir = tempfile::tempdir().unwrap();
        let lock_path = dir.path().join("exclusive.lock");
        let mut opts = OpenOptions::new();
        configure(&mut opts);
        let file = opts
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .unwrap();
        ensure_non_inheritable(&file).unwrap();
        let mut flags = 0u32;
        unsafe {
            GetHandleInformation(HANDLE(file.as_raw_handle()), &mut flags).unwrap();
        }
        assert_eq!(flags & HANDLE_FLAG_INHERIT.0, 0);

        let mut cmd = crate::platform::command("cmd.exe");
        cmd.args(["/d", "/c", "echo", "ok"]);
        let out = spawn_output(&mut cmd).unwrap();
        assert!(out.status.success());
        drop(file);
        // After dropping `file`, no background child holds the share_mode(0) lock.
        let reopened = OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(&lock_path);
        assert!(reopened.is_ok());
    }
}
