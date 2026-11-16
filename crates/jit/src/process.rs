//! The `process` module is the single owner of PID conversion and process liveness. Its guard
//! prevents sentinel or lossy values from reaching `kill(2)`, and its probe keeps permission-limited
//! live processes from being treated as stale.

/// Converts a PID only when it is positive and representable by `kill(2)`'s `i32` interface.
pub fn checked_pid(pid: u32) -> Option<i32> {
    i32::try_from(pid).ok().filter(|pid| *pid > 0)
}

/// Converts a safe PID to the negative process-group ID used by `kill(2)`; PID 1 is refused
/// because negating it would target every process owned by the caller.
pub fn process_group_target(pid: u32) -> Option<i32> {
    checked_pid(pid).filter(|pid| *pid > 1).map(|pid| -pid)
}

/// Returns whether a PID should be treated as live. A guard refusal or `ESRCH` is dead; success,
/// `EPERM`, and any other errno are alive. On non-Unix platforms, an accepted PID is alive. In
/// particular, a lock or server held by another user's live process must not be treated as stale.
pub(crate) fn is_alive(pid: u32) -> bool {
    checked_pid(pid).is_some_and(probe)
}

/// Returns whether any process belongs to the group `pgid` leads, under the same errno policy as
/// `is_alive`. A guard refusal (pgid 0, 1, or unrepresentable) is dead.
pub fn is_group_alive(pgid: u32) -> bool {
    process_group_target(pgid).is_some_and(probe)
}

/// Returns whether a process that has not exited belongs to the group `pgid` leads. Unlike
/// [`is_group_alive`], an exited but unreaped member (a zombie) does not count, so a caller that
/// holds the leader unreaped can watch the rest of its group exit. Linux reads `/proc`; elsewhere,
/// and when `/proc` is unreadable, a zombie cannot be told apart and this is [`is_group_alive`].
pub(crate) fn is_group_running(pgid: u32) -> bool {
    #[cfg(target_os = "linux")]
    if let Ok(entries) = std::fs::read_dir("/proc") {
        return process_group_target(pgid).is_some()
            && entries
                .flatten()
                .filter(|entry| {
                    entry
                        .file_name()
                        .to_str()
                        .is_some_and(|name| name.parse::<u32>().is_ok())
                })
                .filter_map(|entry| std::fs::read_to_string(entry.path().join("stat")).ok())
                .any(|stat| is_running_in_group(&stat, pgid));
    }
    is_group_alive(pgid)
}

/// Whether a `/proc/<pid>/stat` line describes a process in group `pgid` that has not exited.
/// The command name is parenthesised and may itself contain `)`, so fields are read after the last.
#[cfg(any(target_os = "linux", test))]
fn is_running_in_group(stat: &str, pgid: u32) -> bool {
    stat.rsplit_once(')').is_some_and(|(_, fields)| {
        let mut fields = fields.split_whitespace();
        let state = fields.next();
        let group = fields.nth(1).and_then(|group| group.parse::<u32>().ok());
        state.is_some_and(|state| !matches!(state, "Z" | "X" | "x")) && group == Some(pgid)
    })
}

/// The module's only signal-zero probe over an already-guarded `kill(2)` target.
fn probe(target: i32) -> bool {
    #[cfg(unix)]
    {
        use nix::sys::signal::kill;
        use nix::unistd::Pid;

        probe_result_is_alive(kill(Pid::from_raw(target), None))
    }
    #[cfg(not(unix))]
    {
        let _ = target;
        true
    }
}

#[cfg(unix)]
fn probe_result_is_alive(result: Result<(), nix::errno::Errno>) -> bool {
    match result {
        Ok(()) | Err(nix::errno::Errno::EPERM) => true,
        Err(nix::errno::Errno::ESRCH) => false,
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        checked_pid, is_alive, is_group_alive, is_group_running, is_running_in_group,
        process_group_target,
    };

    #[cfg(unix)]
    use super::probe_result_is_alive;

    #[test]
    fn test_is_alive_reports_current_process_alive() {
        assert!(is_alive(std::process::id()));
    }

    #[cfg(unix)]
    #[test]
    fn test_is_alive_reports_dead_for_exited_process() {
        let mut child = std::process::Command::new("true")
            .spawn()
            .expect("failed to spawn 'true'");
        let pid = child.id();
        child.wait().expect("failed to wait on child");

        assert!(!is_alive(pid));
    }

    #[test]
    fn test_is_alive_rejects_guard_refused_pids() {
        assert!(!is_alive(0));
        assert!(!is_alive(u32::MAX));
    }

    #[test]
    fn test_is_group_alive_rejects_guard_refused_pgids() {
        assert!(!is_group_alive(0));
        assert!(!is_group_alive(1));
        assert!(!is_group_alive(u32::MAX));
    }

    #[cfg(unix)]
    #[test]
    fn test_is_group_alive_reports_own_group_alive() {
        use nix::unistd::getpgrp;
        assert!(is_group_alive(getpgrp().as_raw() as u32));
    }

    #[test]
    fn test_is_running_in_group_reads_state_and_group_after_the_command_name() {
        let stat = |state: &str, group: u32| format!("42 (a) b) {state} 1 {group} 42 0");
        assert!(is_running_in_group(&stat("S", 42), 42));
        assert!(!is_running_in_group(&stat("S", 7), 42));
        assert!(!is_running_in_group(&stat("Z", 42), 42));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_is_group_running_ignores_an_exited_unreaped_leader() {
        use std::os::unix::process::CommandExt;
        let mut child = std::process::Command::new("true")
            .process_group(0)
            .spawn()
            .expect("failed to spawn 'true'");
        let pgid = child.id();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while is_group_running(pgid) && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        let running = is_group_running(pgid);
        let signal_reachable = is_group_alive(pgid);
        child.wait().expect("failed to wait on child");
        assert!(!running, "an exited leader counts as running");
        assert!(
            signal_reachable,
            "the unreaped leader still reserves its group"
        );
    }

    #[test]
    fn test_checked_pid_rejects_zero_and_overflow() {
        assert_eq!(checked_pid(0), None);
        assert_eq!(checked_pid(u32::MAX), None);
    }

    #[test]
    fn test_process_group_target_rejects_unsafe_pids() {
        assert_eq!(process_group_target(0), None);
        assert_eq!(process_group_target(1), None);
        assert_eq!(process_group_target(u32::MAX), None);
    }

    #[test]
    fn test_process_group_target_converts_pid_to_negative_group_id() {
        assert_eq!(process_group_target(42), Some(-42));
    }

    #[cfg(unix)]
    #[test]
    fn test_probe_treats_permission_denied_as_alive() {
        assert!(probe_result_is_alive(Err(nix::errno::Errno::EPERM)));
    }

    #[cfg(unix)]
    #[test]
    fn test_probe_treats_no_such_process_as_dead() {
        assert!(!probe_result_is_alive(Err(nix::errno::Errno::ESRCH)));
    }
}
