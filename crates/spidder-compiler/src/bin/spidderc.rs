//! `spidderc` — the original name of `spidder`, kept so existing scripts work.
//!
//! It only starts the `spidder` beside it. A second copy of the whole program
//! would make the package twice as large.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let spidder = match beside() {
        Ok(path) => path,
        Err(err) => return cannot_start(Path::new("spidder"), &err),
    };
    let mut command = Command::new(&spidder);
    command.args(std::env::args_os().skip(1));
    let err = become_or_wait_for(command);
    cannot_start(&spidder, &err)
}

/// The `spidder` installed with this program, never another one on the path:
/// that could be a different version. A link leads to the real folder.
fn beside() -> std::io::Result<PathBuf> {
    let mut this = std::env::current_exe()?;
    if this.is_symlink() {
        this = this.canonicalize()?;
    }
    Ok(this.with_file_name(format!("spidder{}", std::env::consts::EXE_SUFFIX)))
}

fn cannot_start(spidder: &Path, err: &std::io::Error) -> ExitCode {
    eprintln!("error: `spidderc` starts {}, and cannot: {err}", spidder.display());
    eprintln!("Install spidder again: pip install --force-reinstall spidder");
    ExitCode::from(2)
}

/// This process becomes `spidder`: the same input, output, exit code and
/// process id. Returns only if it cannot.
#[cfg(unix)]
fn become_or_wait_for(mut command: Command) -> std::io::Error {
    use std::os::unix::process::CommandExt;
    command.exec()
}

/// Windows cannot replace a process, so this one waits for `spidder` and ends
/// with its exit code. Returns only if it cannot start it.
#[cfg(windows)]
fn become_or_wait_for(mut command: Command) -> std::io::Error {
    windows::leave_ctrl_c_to_the_child();
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(err) => return err,
    };
    windows::end_with_this_process(&child);
    match child.wait() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(err) => err,
    }
}

/// What the standard library has no name for. The numbers and the layouts are
/// from the Windows SDK's `winnt.h`.
#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;

    /// `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`.
    #[repr(C)]
    #[derive(Default)]
    struct Limits {
        process_time: i64,
        job_time: i64,
        flags: u32,
        working_set: [usize; 2],
        active_processes: u32,
        affinity: usize,
        priority: u32,
        scheduling: u32,
        io: [u64; 6],
        memory: [usize; 4],
    }

    /// `JobObjectExtendedLimitInformation`.
    const EXTENDED_LIMITS: i32 = 9;
    /// `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.
    const KILL_ON_CLOSE: u32 = 0x2000;
    /// `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`: what `spidder` starts, such as
    /// a browser, is not in the job.
    const CHILDREN_LEAVE: u32 = 0x1000;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
        fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> *mut c_void;
        fn SetInformationJobObject(job: *mut c_void, class: i32, limits: *const Limits, size: u32) -> i32;
        fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
    }

    /// Says that Ctrl+C (0) and Ctrl+Break (1) are dealt with: `spidder` gets
    /// them too, and this process ends when it does.
    unsafe extern "system" fn handled(event: u32) -> i32 {
        i32::from(event <= 1)
    }

    pub fn leave_ctrl_c_to_the_child() {
        // SAFETY: `handled` is there as long as the process, and only compares a number.
        unsafe { SetConsoleCtrlHandler(Some(handled), 1) };
    }

    /// Whoever stops `spidderc` stops `spidder`. The job is closed when this
    /// process ends, however it ends, and closing it ends the child. Without a
    /// job, `spidder` still runs, so a failure here is not an error.
    pub fn end_with_this_process(child: &Child) {
        let limits = Limits { flags: KILL_ON_CLOSE | CHILDREN_LEAVE, ..Limits::default() };
        // SAFETY: both handles are open, `limits` has the layout and the size
        // that this class of information asks for, and the job's handle is
        // left open on purpose.
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if !job.is_null() && SetInformationJobObject(job, EXTENDED_LIMITS, &limits, size_of::<Limits>() as u32) != 0 {
                AssignProcessToJobObject(job, child.as_raw_handle());
            }
        }
    }
}
