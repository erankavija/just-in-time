//! Cross-process lock contention: a jit command queued behind another holder
//! waits for the configured lock wait, and a wait that expires is reported as a
//! lock timeout rather than as the command's own failure.

use jit::storage::{FileLocker, LockMode};
use jit::test_cli::JitCli;
use serde_json::Value;
use std::process::Output;
use std::time::Duration;

fn succeeded(output: Output) -> Output {
    assert!(
        output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn envelope(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "no JSON envelope: {error}\nstdout={}\nstderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn assert_lock_timeout(output: &Output) {
    assert!(
        !output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        envelope(output)["error"]["code"],
        jit::output::ErrorCode::LockTimeout.as_str()
    );
}

#[test]
fn test_claim_coordination_lock_honors_configured_wait() {
    let cli = JitCli::initialised().unwrap();
    cli.init_git().unwrap().commit("root").unwrap();
    let id = cli.create_issue(["Claimable"]).unwrap();
    let locks = cli.root().join(".git/jit/locks");
    std::fs::create_dir_all(&locks).unwrap();
    let _held = FileLocker::new(Duration::from_secs(5))
        .lock_exclusive(&locks.join("claims.lock"))
        .unwrap();

    let started = std::time::Instant::now();
    let output = cli
        .command_with_env(
            [
                "claim",
                "acquire",
                &id,
                "--agent-id",
                "agent:lock-test",
                "--json",
            ],
            [("JIT_LOCK_TIMEOUT", "1")],
        )
        .output()
        .unwrap();

    assert_lock_timeout(&output);
    // The one-second configured wait, not the default, bounded the claim wait.
    assert!(
        started.elapsed() < Duration::from_secs(jit::runtime_defaults::LOCK_TIMEOUT_SECS / 2),
        "claim coordination ignored JIT_LOCK_TIMEOUT: waited {:?}",
        started.elapsed()
    );
}

#[test]
fn test_concurrent_mutations_queue_behind_a_holder_under_the_default_wait() {
    let cli = JitCli::initialised().unwrap();
    cli.init_git().unwrap().commit("root").unwrap();
    let held = FileLocker::new(Duration::from_secs(5))
        .lock_directory(cli.root(), LockMode::Exclusive)
        .unwrap();
    let contenders = ["First", "Second"].map(|title| {
        cli.command(["issue", "create", title, "--json"])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap()
    });

    // Both contenders start while the lock is held and must queue behind it.
    std::thread::sleep(Duration::from_secs(2));
    drop(held);

    contenders.into_iter().for_each(|contender| {
        succeeded(contender.wait_with_output().unwrap());
    });
    assert_eq!(
        cli.run_json(["issue", "list"]).unwrap()["issues"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn test_validate_reads_while_a_writer_holds_the_bootstrap_lock() {
    let cli = JitCli::initialised().unwrap();
    cli.create_issue(["Validated"]).unwrap();
    let _held = FileLocker::new(Duration::from_secs(5))
        .lock_directory(cli.root(), LockMode::Exclusive)
        .unwrap();

    // A read waiting on the holder would time out after one second.
    let output = cli
        .command_with_env(["validate", "--json"], [("JIT_LOCK_TIMEOUT", "1")])
        .output()
        .unwrap();

    assert_eq!(envelope(&succeeded(output))["valid"], true);
}

/// Whether process `pid` holds a descriptor open on the directory `inode`
/// names.
fn holds_descriptor_on(pid: u32, inode: (u64, u64)) -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::read_dir(format!("/proc/{pid}/fd"))
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            std::fs::metadata(entry.path())
                .is_ok_and(|metadata| (metadata.dev(), metadata.ino()) == inode)
        })
}

/// Wait, up to a bound, until every process in `pids` holds a descriptor open
/// on the directory `inode` names.
///
/// A jit lock wait polls a non-blocking `flock`, so a waiter never appears in
/// `/proc/locks` as a blocked request; the descriptor it polls with, held open
/// for the whole wait, is what shows it queued.
fn await_descriptors_on(pids: &[u32], inode: (u64, u64)) {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while !pids.iter().all(|pid| holds_descriptor_on(*pid, inode)) {
        assert!(
            std::time::Instant::now() < deadline,
            "an initializer never opened the worktree directory to lock it"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Two first initializations of one worktree queued behind its bootstrap lock
/// serialize: one creates the store and the other finds it complete.
///
/// The test holds the lock the way an initializer does and releases it only
/// once both contenders hold the directory open to lock it. A probe with no
/// wait shows that what holds them is this lock, and both are still waiting
/// on it after the probe.
#[test]
fn test_init_concurrent_first_initializations_serialize_on_the_worktree_lock() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap().commit("base").unwrap();
    let held = FileLocker::new(Duration::from_secs(5))
        .lock_directory(cli.root(), LockMode::Exclusive)
        .unwrap();
    let inode = {
        use std::os::unix::fs::MetadataExt;
        let metadata = std::fs::metadata(cli.root()).unwrap();
        (metadata.dev(), metadata.ino())
    };
    let mut contenders = [0, 1].map(|_| {
        cli.command(["init", "--json"])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap()
    });
    let pids = contenders.each_ref().map(std::process::Child::id);
    await_descriptors_on(&pids, inode);

    assert_lock_timeout(
        &cli.command_with_env(["init", "--json"], [("JIT_LOCK_TIMEOUT", "0")])
            .output()
            .unwrap(),
    );
    for contender in &mut contenders {
        assert!(
            contender.try_wait().unwrap().is_none(),
            "an initializer finished while the worktree lock was held"
        );
        assert!(
            holds_descriptor_on(contender.id(), inode),
            "an initializer stopped waiting on the worktree lock while it was held"
        );
    }
    assert!(!cli.root().join(".jit").exists());
    drop(held);

    let created = contenders.map(|contender| {
        let output = succeeded(contender.wait_with_output().unwrap());
        !envelope(&output)["created_paths"]
            .as_array()
            .unwrap()
            .is_empty()
    });
    assert_eq!(
        created.iter().filter(|created| **created).count(),
        1,
        "exactly one initializer creates the store"
    );
    assert_eq!(
        envelope(&succeeded(
            cli.command(["validate", "--json"]).output().unwrap()
        ))["valid"],
        true
    );
}

/// The bootstrap lock opens the worktree root read-only, so a mutation needs
/// no write access to the directory holding the data root.
#[test]
fn test_issue_create_succeeds_when_the_data_root_parent_is_not_writable() {
    use std::os::unix::fs::PermissionsExt;

    let cli = JitCli::initialised().unwrap();
    let mode =
        |mode| std::fs::set_permissions(cli.root(), std::fs::Permissions::from_mode(mode)).unwrap();
    mode(0o555);
    let denied = std::fs::write(cli.root().join("probe"), b"").is_err();
    let created = cli
        .command(["issue", "create", "Read-only root"])
        .output()
        .unwrap();
    let listed = cli.command(["issue", "list"]).output().unwrap();
    mode(0o755);

    assert!(
        denied,
        "required precondition: the worktree root is not writable"
    );
    succeeded(created);
    succeeded(listed);
}
