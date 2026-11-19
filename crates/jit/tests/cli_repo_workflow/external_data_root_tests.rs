//! A store every checkout of one code repository shares coordinates claims
//! across those checkouts, each of which keeps its own identity. The store is
//! outside every checkout, or the top level of its own repository mounted at
//! the primary's `.jit`, whose ignored `control/` then holds the control plane;
//! `JIT_DATA_DIR` selects it.

use jit::output::ErrorCode;
use jit::test_cli::JitCli;
use jit::test_lease_store::history_path;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Output;

/// A shared-store fixture, answered as `(primary, linked, store)`.
type SharedStoreLayout = fn() -> anyhow::Result<(JitCli, JitCli, PathBuf)>;

#[test]
fn test_gate_evaluation_refuses_an_invocation_from_another_checkout_before_starting_checker() {
    let (primary, linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    json_over(
        &primary,
        &store,
        &[
            "gate",
            "define",
            "checkout",
            "--title",
            "Checkout",
            "--description",
            "Checkout",
            "--mode",
            "auto",
            "--checker-command",
            "touch checker-started",
        ],
    );
    let issue = create_issue(&primary, &store, "Refused checker");
    json_over(&primary, &store, &["gate", "add", &issue, "checkout"]);
    let output = linked
        .command_with_env(
            ["gate", "evaluate", &issue, "checkout", "--json"],
            [("JIT_WORKTREE_ROOT", primary.root())],
        )
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let failure: Value = serde_json::from_slice(&output.stdout).unwrap();
    let details = &failure["error"]["details"];
    assert_eq!(
        Path::new(details["invocation_dir"].as_str().unwrap()),
        linked.root()
    );
    assert_eq!(
        Path::new(details["code_root"].as_str().unwrap()),
        primary.root()
    );
    assert!(!primary.root().join("checker-started").exists());
    let history = json_over(&primary, &store, &["gate", "status", &issue, "--all"]);
    assert!(
        history["results"].as_array().unwrap().is_empty(),
        "{history}"
    );
}

#[test]
fn test_gate_evaluation_over_store_repository_records_each_invoking_checkouts_directory_and_head() {
    let (primary, linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    json_over(
        &primary,
        &store,
        &[
            "gate",
            "define",
            "checkout",
            "--title",
            "Checkout",
            "--description",
            "Checkout",
            "--mode",
            "auto",
            "--checker-command",
            "pwd",
            "--working-dir",
            "checks",
        ],
    );
    std::fs::write(linked.root().join("branch.txt"), "linked commit").unwrap();
    linked.commit("distinct linked head").unwrap();
    for checkout in [&primary, &linked] {
        std::fs::create_dir(checkout.root().join("checks")).unwrap();
        std::fs::create_dir(checkout.root().join("nested")).unwrap();
        let invocation = checkout.at(checkout.root().join("nested"));
        for explicit_store in [false, true] {
            let issue = create_issue(checkout, &store, "Checkout evidence");
            json_over(checkout, &store, &["gate", "add", &issue, "checkout"]);
            let output = invocation
                .command_with_env(
                    ["gate", "evaluate", &issue, "checkout", "--json"],
                    explicit_store.then_some(("JIT_DATA_DIR", store.as_path())),
                )
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            let history = json_over(&primary, &store, &["gate", "status", &issue, "--all"]);
            let runs = history["results"].as_array().unwrap();
            let run = runs.first().unwrap();
            assert_eq!(
                Path::new(run["stdout"].as_str().unwrap().trim()),
                checkout.root().join("checks")
            );
            assert_eq!(
                run["commit"],
                checkout.git(["rev-parse", "HEAD"]).unwrap().trim()
            );
            assert_eq!(
                run["branch"],
                checkout.git(["branch", "--show-current"]).unwrap().trim()
            );
        }
    }
}

/// Run each named contract over both shared-store layouts.
macro_rules! over_shared_stores {
    ($($contract:ident),* $(,)?) => {$(
        mod $contract {
            #[test]
            fn over_external_store() {
                super::$contract(jit::test_cli::JitCli::linked_checkouts_over_external_store);
            }

            #[test]
            fn over_store_repository() {
                super::$contract(jit::test_cli::JitCli::linked_checkouts_over_store_repository);
            }
        }
    )*};
}

over_shared_stores!(
    test_linked_checkouts_share_claims_under_the_layouts_control_plane,
    test_issue_create_from_linked_checkout_passes_the_refusing_write_policy,
    test_issue_update_enforces_the_lease_of_another_checkout,
    test_worktree_info_alternating_checkouts_keeps_ids_without_relocation,
    test_worktree_info_from_checkout_subdirectory_is_the_same_checkout,
    test_worktree_commands_concurrent_across_checkouts_leave_each_identity,
    test_worktree_list_from_either_checkout_reports_each_id_and_claims,
    test_worktree_list_records_the_id_the_unvisited_sibling_then_reports,
    test_validate_leases_recognises_a_lease_held_by_a_sibling_checkout,
    test_worktree_info_neither_reads_nor_rewrites_a_stale_store_identity,
    test_validate_warns_for_documents_absent_from_the_validating_checkout,
    test_validate_pinned_documents_use_shared_code_history,
);

fn test_validate_pinned_documents_use_shared_code_history(layout: SharedStoreLayout) {
    let (primary, linked, store) = layout().unwrap();
    let base = primary.git(["rev-parse", "HEAD"]).unwrap();
    let issue = create_issue(&linked, &store, "Pinned branch document");
    let path = "pinned-note.md";
    std::fs::write(linked.root().join(path), "# Pinned note\n").unwrap();
    linked.commit("document on linked branch").unwrap();
    let commit = linked.git(["rev-parse", "HEAD"]).unwrap();
    let pin = |revision: &str| {
        json_over(
            &linked,
            &store,
            &[
                "doc",
                "add",
                &issue,
                path,
                "--commit",
                revision.trim(),
                "--skip-scan",
            ],
        )
    };
    pin(&commit);
    assert!(!primary.root().join(path).exists());
    json_over(&primary, &store, &["validate"]);

    pin(&base);
    let failed = run_over(&primary, &store, &["validate"]);
    assert!(!failed.status.success(), "{failed:?}");
    let report: Value = serde_json::from_slice(&failed.stdout).unwrap();
    let reason = report["error"]["details"]["integrity_error"]
        .as_str()
        .unwrap();
    assert!(
        reason.contains(path) && reason.contains(base.trim()),
        "{report}"
    );
}

fn test_validate_warns_for_documents_absent_from_the_validating_checkout(
    layout: SharedStoreLayout,
) {
    for (state, landed) in [("in_progress", false), ("done", false), ("done", true)] {
        let (primary, linked, store) = layout().unwrap();
        let (author, validator) = if landed {
            (&primary, &linked)
        } else {
            (&linked, &primary)
        };
        let issue = create_issue(author, &store, "Document on another branch");
        json_over(
            author,
            &store,
            &["issue", "update", &issue, "--state", state],
        );
        let paths = ["branch-note.md", "branch-report.md"];
        for path in paths {
            std::fs::write(author.root().join(path), "# Branch note\n").unwrap();
            json_over(author, &store, &["doc", "add", &issue, path]);
        }
        author.commit("document on author branch").unwrap();
        assert!(paths
            .iter()
            .all(|path| !validator.root().join(path).exists()));

        let whole = json_over(validator, &store, &["validate"]);
        let selected = json_over(validator, &store, &["validate", &issue]);
        let findings = whole["rule_findings"].as_array().unwrap();
        let warnings: Vec<_> = findings
            .iter()
            .filter(|finding| finding["issue_id"] == issue)
            .collect();
        assert_eq!(warnings.len(), paths.len(), "{whole}");
        for path in paths {
            let warning = warnings
                .iter()
                .find(|finding| finding["message"].as_str().unwrap().contains(path))
                .unwrap();
            assert_eq!(warning["severity"], "warn", "{whole}");
            assert!(
                selected["findings"].as_array().unwrap().contains(warning),
                "{selected}"
            );
        }
        let human = validator
            .command_with_env(["validate"], [("JIT_DATA_DIR", &store)])
            .output()
            .unwrap();
        assert!(human.status.success(), "{human:?}");
        let stdout = String::from_utf8(human.stdout).unwrap();
        assert!(
            paths.iter().all(|path| stdout.contains(path)) && stdout.contains(&issue),
            "{stdout}"
        );
    }
}

fn run_over(cli: &JitCli, store: &Path, args: &[&str]) -> Output {
    cli.command_with_env(
        args.iter().copied().chain(["--json"]),
        [("JIT_DATA_DIR", store)],
    )
    .output()
    .expect("spawn jit")
}

fn json_over(cli: &JitCli, store: &Path, args: &[&str]) -> Value {
    let output = run_over(cli, store, args);
    assert!(output.status.success(), "{args:?}: {output:?}");
    serde_json::from_slice(&output.stdout).expect("--json prints one document")
}

fn create_issue(cli: &JitCli, store: &Path, title: &str) -> String {
    json_over(cli, store, &["issue", "create", "--title", title])["id"]
        .as_str()
        .expect("creation names the issue")
        .to_owned()
}

fn acquire(cli: &JitCli, store: &Path, issue: &str, agent: &str) -> Output {
    run_over(
        cli,
        store,
        &[
            "claim",
            "acquire",
            issue,
            "--ttl",
            "600",
            "--agent-id",
            agent,
        ],
    )
}

fn listed_issues(cli: &JitCli, store: &Path) -> Vec<String> {
    let listed = json_over(cli, store, &["claim", "list"]);
    listed["leases"]
        .as_array()
        .expect("the listing carries leases")
        .iter()
        .map(|lease| lease["issue_id"].as_str().unwrap().to_owned())
        .collect()
}

fn assert_recovers_claims(cli: &JitCli, store: &Path) {
    let report = json_over(cli, store, &["recover"]);
    assert_eq!(report["claims_lease_recovery"]["status"], "completed");
    assert!(
        !report["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| warning["kind"] == "claims_lease_recovery_skipped"),
        "{report}"
    );
}

/// The control plane a shared store's layout uses: the store's ignored
/// `control/` when the store is its own repository, else the code
/// repository's `.git/jit`.
fn control_plane_of(primary: &JitCli, store: &Path) -> PathBuf {
    match store.join(".git").is_dir() {
        true => store.join(jit::repository_state::CONTROL_DIR),
        false => primary
            .root()
            .join(".git")
            .canonicalize()
            .unwrap()
            .join("jit"),
    }
}

fn test_linked_checkouts_share_claims_under_the_layouts_control_plane(layout: SharedStoreLayout) {
    let (primary, linked, store) = layout().unwrap();
    let common_dir = primary.root().join(".git").canonicalize().unwrap();
    let control_plane = control_plane_of(&primary, &store);

    let primary_info = json_over(&primary, &store, &["worktree", "info"]);
    let linked_info = json_over(&linked, &store, &["worktree", "info"]);
    assert_eq!(primary_info["data_root"].as_str(), store.to_str());
    assert_eq!(linked_info["data_root"], primary_info["data_root"]);
    assert_eq!(primary_info["is_main_worktree"], true);
    assert_eq!(linked_info["is_main_worktree"], false);
    for (info, checkout) in [(&primary_info, &primary), (&linked_info, &linked)] {
        assert_eq!(info["code_root"].as_str(), checkout.root().to_str());
        assert_eq!(
            Path::new(info["root_path"].as_str().unwrap()),
            checkout.root().canonicalize().unwrap()
        );
        assert_eq!(
            info["branch"].as_str().unwrap(),
            checkout.git(["branch", "--show-current"]).unwrap().trim()
        );
    }
    assert_eq!(
        Path::new(linked_info["common_dir"].as_str().unwrap()),
        common_dir
    );
    assert_eq!(
        Path::new(primary_info["common_dir"].as_str().unwrap()),
        common_dir
    );
    for info in [&primary_info, &linked_info] {
        assert_eq!(
            Path::new(info["control_plane"].as_str().unwrap()),
            control_plane
        );
        assert!(Path::new(info["identity_file"].as_str().unwrap()).is_file());
    }
    assert_ne!(primary_info["identity_file"], linked_info["identity_file"]);

    let from_primary = create_issue(&primary, &store, "Leased from the primary");
    let from_linked = create_issue(&linked, &store, "Leased from the linked checkout");

    let acquired = acquire(&primary, &store, &from_primary, "agent:primary");
    assert!(acquired.status.success(), "{acquired:?}");
    assert!(history_path(&control_plane).is_file());
    assert_eq!(
        listed_issues(&linked, &store),
        std::slice::from_ref(&from_primary)
    );
    let refused = acquire(&linked, &store, &from_primary, "agent:linked");
    assert!(!refused.status.success(), "{refused:?}");
    assert!(
        String::from_utf8_lossy(&refused.stdout).contains("already claimed"),
        "{refused:?}"
    );

    let acquired = acquire(&linked, &store, &from_linked, "agent:linked");
    assert!(acquired.status.success(), "{acquired:?}");
    assert_eq!(listed_issues(&primary, &store).len(), 2);
    let refused = acquire(&primary, &store, &from_linked, "agent:primary");
    assert!(!refused.status.success(), "{refused:?}");

    assert_recovers_claims(&primary, &store);
    assert_recovers_claims(&linked, &store);
}

fn test_issue_create_from_linked_checkout_passes_the_refusing_write_policy(
    layout: SharedStoreLayout,
) {
    let (_primary, linked, store) = layout().unwrap();
    let config = store.join("config.toml");
    let declared = std::fs::read_to_string(&config).unwrap()
        + "\n[worktree]\nenforce_leases = \"off\"\nwrite_policy = \"refuse\"\n";
    std::fs::write(&config, declared).unwrap();

    create_issue(&linked, &store, "Written from a linked checkout");
}

/// The owner's own write passes and another agent's is refused, though the
/// writing checkout's worktree id differs from the id on the lease.
fn test_issue_update_enforces_the_lease_of_another_checkout(layout: SharedStoreLayout) {
    let (primary, linked, store) = layout().unwrap();
    let config = store.join("config.toml");
    let declared =
        std::fs::read_to_string(&config).unwrap() + "\n[worktree]\nenforce_leases = \"strict\"\n";
    std::fs::write(&config, declared).unwrap();
    let issue = create_issue(&primary, &store, "Leased");
    let acquired = acquire(&primary, &store, &issue, "agent:owner");
    assert!(acquired.status.success(), "{acquired:?}");

    let update = |agent: &str| {
        linked
            .command_with_env(
                ["issue", "update", &issue, "--priority", "high", "--json"],
                [
                    ("JIT_DATA_DIR", store.as_os_str()),
                    ("JIT_AGENT_ID", agent.as_ref()),
                ],
            )
            .output()
            .unwrap()
    };

    let owned = update("agent:owner");
    assert!(owned.status.success(), "{owned:?}");
    let foreign = update("agent:other");
    assert!(!foreign.status.success(), "{foreign:?}");
    assert!(
        String::from_utf8_lossy(&foreign.stdout).contains("agent:owner"),
        "{foreign:?}"
    );
}

#[test]
fn test_recover_and_claims_outside_every_checkout_over_external_store_report_the_git_requirement() {
    let outside = JitCli::uninitialised().unwrap();
    let holder = tempfile::TempDir::new().unwrap();
    let store: PathBuf = holder.path().join("store");
    assert!(run_over(&outside, &store, &["init"]).status.success());

    let report = json_over(&outside, &store, &["recover"]);
    assert_eq!(report["claims_lease_recovery"]["status"], "skipped");
    assert_eq!(report["claims_lease_recovery"]["reason"], "requires_git");

    let listed = run_over(&outside, &store, &["claim", "list"]);
    assert!(!listed.status.success(), "{listed:?}");
    let failure: Value = serde_json::from_slice(&listed.stdout).unwrap();
    assert_eq!(
        failure["error"]["code"].as_str(),
        Some(ErrorCode::RequiresGit.as_str())
    );
}

/// The checkout's reported id and the relocations reported on the way to it.
fn identity_over(cli: &JitCli, store: &Path) -> (String, usize) {
    let info = json_over(cli, store, &["worktree", "info"]);
    (
        info["worktree_id"].as_str().unwrap().to_owned(),
        relocations(&info),
    )
}

fn relocations(document: &Value) -> usize {
    document["warnings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|warning| {
            warning
                .as_str()
                .is_some_and(|text| text.contains("Worktree relocated"))
        })
        .count()
}

/// `(id, active claims)` the listing reports for the checkout at `root`.
fn listed_checkout(listing: &Value, root: &Path) -> (String, u64) {
    let root = root.canonicalize().unwrap();
    let entry = listing["worktrees"]
        .as_array()
        .expect("the listing carries worktrees")
        .iter()
        .find(|entry| Path::new(entry["path"].as_str().unwrap()) == root)
        .unwrap_or_else(|| panic!("{} is not listed in {listing}", root.display()));
    (
        entry["worktree_id"].as_str().unwrap().to_owned(),
        entry["active_claims"].as_u64().unwrap(),
    )
}

fn test_worktree_info_alternating_checkouts_keeps_ids_without_relocation(
    layout: SharedStoreLayout,
) {
    let (primary, linked, store) = layout().unwrap();

    let first = identity_over(&primary, &store);
    let second = identity_over(&linked, &store);
    assert_ne!(first.0, second.0);

    for _ in 0..3 {
        assert_eq!(identity_over(&primary, &store), (first.0.clone(), 0));
        assert_eq!(identity_over(&linked, &store), (second.0.clone(), 0));
    }
}

fn test_worktree_info_from_checkout_subdirectory_is_the_same_checkout(layout: SharedStoreLayout) {
    let (primary, _linked, store) = layout().unwrap();
    let (id, _) = identity_over(&primary, &store);
    let subdirectory = primary.at("main/nested");
    std::fs::create_dir(subdirectory.root()).unwrap();

    assert_eq!(identity_over(&subdirectory, &store), (id.clone(), 0));
    assert_eq!(identity_over(&primary, &store), (id, 0));
}

/// Move the linked checkout, answering it at its new path.
fn move_linked(primary: &JitCli, linked: &JitCli) -> JitCli {
    let moved = primary.at("moved");
    primary
        .git([
            "worktree",
            "move",
            linked.root().to_str().unwrap(),
            moved.root().to_str().unwrap(),
        ])
        .unwrap();
    moved
}

#[test]
fn test_worktree_move_over_external_store_reports_one_relocation_and_keeps_the_id() {
    let (primary, linked, store) = JitCli::linked_checkouts_over_external_store().unwrap();
    let (id, _) = identity_over(&linked, &store);
    let moved = move_linked(&primary, &linked);

    assert_eq!(identity_over(&moved, &store), (id.clone(), 1));
    assert_eq!(identity_over(&moved, &store), (id, 0));
}

/// The store repository keys each identity by the checkout's path.
#[test]
fn test_worktree_move_over_store_repository_gets_a_new_id_without_relocation() {
    let (primary, linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    let (id, _) = identity_over(&linked, &store);
    let moved = move_linked(&primary, &linked);

    let (moved_id, relocated) = identity_over(&moved, &store);
    assert_ne!(moved_id, id);
    assert_eq!(relocated, 0);
    assert_eq!(identity_over(&moved, &store), (moved_id, 0));
}

/// Every file below `dir` with its length and modification time.
fn tree_state(dir: &Path) -> Vec<(PathBuf, u64, std::time::SystemTime)> {
    jit::test_utils::tree_entries(dir)
        .into_iter()
        .map(|entry| {
            let metadata = std::fs::symlink_metadata(dir.join(&entry)).unwrap();
            (entry, metadata.len(), metadata.modified().unwrap())
        })
        .collect()
}

/// Claim operations from both checkouts change the control plane in the
/// store's `control/`, which no store commit carries, and nothing under the
/// code repository's Git directory.
#[test]
fn test_claim_operations_over_store_repository_write_only_the_store_control_plane() {
    let (primary, linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    let issue = create_issue(&primary, &store, "Leased");
    let code_git = primary.root().join(".git");
    let before = tree_state(&code_git);
    let run_as = |cli: &JitCli, agent: &str, args: &[&str]| {
        let output = cli
            .command_with_env(
                args.iter().copied().chain(["--json"]),
                [
                    ("JIT_DATA_DIR", store.as_os_str()),
                    ("JIT_AGENT_ID", agent.as_ref()),
                ],
            )
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
    };

    for (cli, agent) in [(&primary, "agent:primary"), (&linked, "agent:linked")] {
        run_as(cli, agent, &["claim", "acquire", &issue, "--ttl", "600"]);
        run_as(cli, agent, &["claim", "heartbeat", &issue]);
        run_as(cli, agent, &["claim", "renew", &issue]);
        run_as(cli, agent, &["claim", "list"]);
        run_as(cli, agent, &["worktree", "list"]);
        run_as(cli, agent, &["validate", "--leases"]);
        run_as(cli, agent, &["claim", "release", &issue]);
        run_as(cli, agent, &["claim", "acquire", &issue, "--ttl", "600"]);
        run_as(
            cli,
            agent,
            &["claim", "force-evict", &issue, "--reason", "test"],
        );
        run_as(cli, agent, &["recover"]);
    }

    assert_eq!(tree_state(&code_git), before);
    let control_plane = control_plane_of(&primary, &store);
    let store_status = std::process::Command::new("git")
        .args([
            "-C",
            store.to_str().unwrap(),
            "status",
            "--porcelain",
            "--ignored",
        ])
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&store_status.stdout)
            .lines()
            .any(|line| line == format!("!! {}/", jit::repository_state::CONTROL_DIR)),
        "{store_status:?}"
    );
    for written in ["leases", "claims.seq", "claims.jsonl", "locks/claims.lock"] {
        assert!(control_plane.join(written).exists(), "{written}");
    }
}

/// Claims state an earlier binary left in the code repository's Git
/// directories refuses claim and identity commands until `jit recover` moves
/// it, after which the lease and each checkout's id hold.
#[test]
fn test_recover_over_store_repository_moves_legacy_claims_state_out_of_the_code_git_dirs() {
    let (primary, linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    let issue = create_issue(&primary, &store, "Leased before the move");
    let acquired = acquire(&linked, &store, &issue, "agent:holder");
    assert!(acquired.status.success(), "{acquired:?}");
    let ids = [&primary, &linked].map(|cli| identity_over(cli, &store).0);
    // Lay the state out where earlier binaries kept it.
    let control_plane = control_plane_of(&primary, &store);
    let code_common = primary.root().join(".git");
    let linked_git_dir = PathBuf::from(
        linked
            .git(["rev-parse", "--absolute-git-dir"])
            .unwrap()
            .trim(),
    );
    let identities = |cli: &JitCli| {
        let info = json_over(cli, &store, &["worktree", "info"]);
        PathBuf::from(info["identity_file"].as_str().unwrap())
    };
    let (primary_identity, linked_identity) = (identities(&primary), identities(&linked));
    std::fs::rename(&control_plane, code_common.join("jit")).unwrap();
    std::fs::create_dir_all(linked_git_dir.join("jit")).unwrap();
    let primary_legacy = code_common
        .join("jit")
        .join(primary_identity.strip_prefix(&control_plane).unwrap());
    std::fs::rename(&primary_legacy, code_common.join("jit/worktree.json")).unwrap();
    let linked_legacy = code_common
        .join("jit")
        .join(linked_identity.strip_prefix(&control_plane).unwrap());
    std::fs::rename(&linked_legacy, linked_git_dir.join("jit/worktree.json")).unwrap();
    std::fs::remove_dir_all(code_common.join("jit/worktrees")).unwrap();

    for (cli, args) in [
        (&linked, &["claim", "list"][..]),
        (&primary, &["worktree", "info"][..]),
    ] {
        let refused = run_over(cli, &store, args);
        assert!(!refused.status.success(), "{refused:?}");
        assert!(
            String::from_utf8_lossy(&refused.stdout).contains("jit recover"),
            "{refused:?}"
        );
    }

    let report = json_over(&linked, &store, &["recover"]);

    assert_eq!(report["control_plane_migrated"], true, "{report}");
    assert!(!code_common.join("jit").exists());
    assert!(!linked_git_dir.join("jit").exists());
    assert_eq!(listed_issues(&primary, &store), [issue]);
    assert_eq!(
        [&primary, &linked].map(|cli| identity_over(cli, &store)),
        ids.map(|id| (id, 0))
    );
}

/// A listing creates a sibling's identity while that sibling creates its own,
/// so every process must still see one id per checkout.
fn test_worktree_commands_concurrent_across_checkouts_leave_each_identity(
    layout: SharedStoreLayout,
) {
    const PROCESSES_PER_CHECKOUT: usize = 6;
    let (primary, linked, store) = layout().unwrap();
    let (primary, linked, store) = (&primary, &linked, store.as_path());

    let observed = std::thread::scope(|scope| {
        let processes = (0..PROCESSES_PER_CHECKOUT)
            .flat_map(|_| [primary, linked])
            .map(|viewer| {
                scope.spawn(move || {
                    let listing = json_over(viewer, store, &["worktree", "list"]);
                    let (own_id, _) = identity_over(viewer, store);
                    let (listed_id, _) = listed_checkout(&listing, viewer.root());
                    assert_eq!(relocations(&listing), 0, "{listing}");
                    assert_eq!(listed_id, own_id, "{listing}");
                    (
                        listed_checkout(&listing, primary.root()).0,
                        listed_checkout(&listing, linked.root()).0,
                    )
                })
            })
            .collect::<Vec<_>>();
        processes
            .into_iter()
            .map(|process| process.join().unwrap())
            .collect::<std::collections::BTreeSet<_>>()
    });

    let settled = (
        identity_over(primary, store).0,
        identity_over(linked, store).0,
    );
    assert_eq!(observed, std::collections::BTreeSet::from([settled]));
}

fn test_worktree_list_from_either_checkout_reports_each_id_and_claims(layout: SharedStoreLayout) {
    let (primary, linked, store) = layout().unwrap();
    let primary_issue = create_issue(&primary, &store, "Leased from the primary");
    let first_linked_issue = create_issue(&linked, &store, "First from the linked checkout");
    let second_linked_issue = create_issue(&linked, &store, "Second from the linked checkout");
    for (cli, issue) in [
        (&primary, &primary_issue),
        (&linked, &first_linked_issue),
        (&linked, &second_linked_issue),
    ] {
        let acquired = acquire(cli, &store, issue, "agent:holder");
        assert!(acquired.status.success(), "{acquired:?}");
    }
    let (primary_id, _) = identity_over(&primary, &store);
    let (linked_id, _) = identity_over(&linked, &store);

    for viewer in [&primary, &linked] {
        let listing = json_over(viewer, &store, &["worktree", "list"]);
        assert_eq!(relocations(&listing), 0, "{listing}");
        assert_eq!(
            listed_checkout(&listing, primary.root()),
            (primary_id.clone(), 1)
        );
        assert_eq!(
            listed_checkout(&listing, linked.root()),
            (linked_id.clone(), 2)
        );
    }
}

fn test_worktree_list_records_the_id_the_unvisited_sibling_then_reports(layout: SharedStoreLayout) {
    let (primary, linked, store) = layout().unwrap();

    let listing = json_over(&primary, &store, &["worktree", "list"]);

    let (listed_id, _) = listed_checkout(&listing, linked.root());
    assert_eq!(identity_over(&linked, &store), (listed_id, 0));
}

fn test_validate_leases_recognises_a_lease_held_by_a_sibling_checkout(layout: SharedStoreLayout) {
    let (primary, linked, store) = layout().unwrap();
    let issue = create_issue(&linked, &store, "Leased from the linked checkout");
    let acquired = acquire(&linked, &store, &issue, "agent:holder");
    assert!(acquired.status.success(), "{acquired:?}");

    let validated = primary
        .command_with_env(["validate", "--leases"], [("JIT_DATA_DIR", &store)])
        .output()
        .unwrap();

    assert!(validated.status.success(), "{validated:?}");
}

/// The identity a shared store once held names whichever checkout wrote last.
fn test_worktree_info_neither_reads_nor_rewrites_a_stale_store_identity(layout: SharedStoreLayout) {
    let (primary, _linked, store) = layout().unwrap();
    let stale = serde_json::json!({
        "schema_version": 1,
        "worktree_id": "wt:deadbeef",
        "branch": "stale",
        "root": "/nonexistent/stale/checkout",
        "created_at": "2026-01-06T20:00:00Z",
    })
    .to_string();
    let stale_file = store.join("worktree.json");
    std::fs::write(&stale_file, &stale).unwrap();

    let (id, relocated) = identity_over(&primary, &store);

    assert_ne!(id, "wt:deadbeef");
    assert_eq!(relocated, 0);
    assert_eq!(std::fs::read_to_string(&stale_file).unwrap(), stale);
}

/// The primary checkout and its subdirectories reach a store kept in its own
/// repository with no selection, and write to it under the default stance.
#[test]
fn test_commands_from_primary_checkout_over_store_repository_need_no_root_selection() {
    let (primary, _linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    let subdirectory = primary.at("main/nested");
    std::fs::create_dir(subdirectory.root()).unwrap();

    for invoker in [&primary, &subdirectory] {
        let created = invoker
            .command(["issue", "create", "--title", "From the primary", "--json"])
            .output()
            .unwrap();
        assert!(created.status.success(), "{created:?}");
        let info = invoker
            .command(["worktree", "info", "--json"])
            .output()
            .unwrap();
        assert!(info.status.success(), "{info:?}");
        let info: Value = serde_json::from_slice(&info.stdout).unwrap();
        assert_eq!(Path::new(info["data_root"].as_str().unwrap()), store);
        assert_eq!(
            Path::new(info["root_path"].as_str().unwrap()),
            primary.root().canonicalize().unwrap()
        );
    }
}

#[test]
fn test_worktree_info_over_store_repository_outside_every_code_checkout_names_both_paths() {
    let (_primary, _linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    let outside = JitCli::uninitialised().unwrap();

    let refused = run_over(&outside, &store, &["worktree", "info"]);

    assert!(!refused.status.success(), "{refused:?}");
    let failure: Value = serde_json::from_slice(&refused.stdout).unwrap();
    assert_eq!(
        failure["error"]["code"].as_str(),
        Some(ErrorCode::RequiresGit.as_str())
    );
    assert_eq!(
        Path::new(failure["error"]["details"]["store"].as_str().unwrap()),
        store
    );
    assert_eq!(
        Path::new(
            failure["error"]["details"]["invocation_dir"]
                .as_str()
                .unwrap()
        ),
        outside.root()
    );
}

/// Discovery from inside the store, with no root selection, reaches the typed
/// refusal rather than a nested `.jit`.
#[test]
fn test_issue_list_from_inside_store_repository_without_selection_names_store_and_invocation_dir() {
    let (primary, _linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    let inside = primary.at("main/.jit");

    let refused = inside
        .command(["issue", "list", "--json"])
        .output()
        .unwrap();

    assert!(!refused.status.success(), "{refused:?}");
    let failure: Value = serde_json::from_slice(&refused.stdout).unwrap();
    assert_eq!(
        failure["error"]["code"].as_str(),
        Some(ErrorCode::RequiresGit.as_str()),
        "{failure}"
    );
    let details = &failure["error"]["details"];
    assert_eq!(Path::new(details["store"].as_str().unwrap()), store);
    assert_eq!(
        Path::new(details["invocation_dir"].as_str().unwrap()),
        inside.root()
    );
}

/// A linked checkout with no `.jit` reaches the store its primary mounts with
/// no selection: it writes under the default stance, and its worktree listing
/// and lease validation report each checkout's identity.
#[test]
fn test_commands_from_linked_checkout_over_store_repository_need_no_root_selection() {
    let (primary, linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    let run = |cli: &JitCli, args: &[&str]| -> Value {
        let output = cli
            .command(args.iter().copied().chain(["--json"]))
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    };
    let claim = |cli: &JitCli, title: &str, agent: &str| {
        let id = run(cli, &["issue", "create", "--title", title])["id"]
            .as_str()
            .unwrap()
            .to_owned();
        run(
            cli,
            &["claim", "acquire", &id, "--ttl", "600", "--agent-id", agent],
        );
    };
    let subdirectory = linked.at("feature/nested");
    std::fs::create_dir(subdirectory.root()).unwrap();

    let linked_info = run(&subdirectory, &["worktree", "info"]);
    assert_eq!(Path::new(linked_info["data_root"].as_str().unwrap()), store);
    assert_eq!(
        Path::new(linked_info["code_root"].as_str().unwrap()),
        linked.root().canonicalize().unwrap()
    );
    claim(&linked, "Leased from the linked checkout", "agent:linked");
    claim(&primary, "Leased from the primary", "agent:primary");
    let primary_id = run(&primary, &["worktree", "info"])["worktree_id"].clone();

    let listing = run(&linked, &["worktree", "list"]);
    assert_eq!(
        listed_checkout(&listing, primary.root()),
        (primary_id.as_str().unwrap().to_owned(), 1)
    );
    assert_eq!(
        listed_checkout(&listing, linked.root()),
        (linked_info["worktree_id"].as_str().unwrap().to_owned(), 1)
    );
    run(&linked, &["validate", "--leases"]);
}
