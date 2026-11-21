# 546cc9e6 completion report

Every non-Linux code path and operating-system mention is removed from the workspace sources,
scripts, documentation and CI. The change landed in three parts.

| Part | Scope | Merge | Files | Lines added / removed |
|---|---|---|---|---|
| A | Rust outside `crates/jit/src/storage/`, `crates/server` | `3d994d64a` | 37 | 58 / 374 |
| B | `scripts/`, `docs/`, `.github/`, `INSTALL.md` | `2f116ea20` | 6 | 44 / 57 |
| C | `crates/jit/src/storage/` (and the restored noun in one guide) | `8bb045f84` | 14 | 26 / 278 |

## Criteria

- **REQ-01.** `grep -rnE "cfg(_attr)?!?\(.*(windows|unix|target_os|target_family)" crates --include='*.rs'`
  prints nothing on main `3d994d64a`. Code gated on Unix or Linux is unconditional. Deleted with
  their branches: the Windows and fallback variants of `std_metadata_identity` and
  `capability_metadata_identity`; the non-Unix variants of `classify_open_failure`, `is_executable`,
  `adopt_mode`, `normalized_mode` and `rename_noreplace_cap`; the non-Unix liveness answer in
  `process.rs`; the alternate shutdown-signal and serve branches in `commands/serve.rs` and
  `crates/server/src/shutdown.rs`.
- **REQ-02.** `grep -nE "^\[target\." Cargo.toml crates/*/Cargo.toml` prints nothing. No manifest
  declared a target-specific section, and no dependency became unused: `cap_primitives`, `fs4` and
  `nix` all serve the Linux paths.
- **REQ-03.** The search below, run on main `3d994d64a`, leaves 19 matches, each read: 17 calls of
  the slice method `.windows(`, and the common noun in `repository_state/image.rs:198` ("earlier
  windows") and `docs/how-to/validation-rules.md:304` ("sub-day windows"). None names an operating
  system.

  ```sh
  git ls-files crates scripts docs dev web/src .github ':(glob)*' \
    | grep -vE "^dev/benchmarks/|^dev/unowned/archive/|^dev/vision/|^Cargo.lock$|^web/package-lock.json$|^\.jit/" \
    | xargs grep -niIE "windows|macos|darwin|cygwin|mingw|msys"
  ```

  `scripts/workflow-contract.sh` keeps only the Linux rows of the upstream tool's checksum table.
  `scripts/rust-build-budget.sh` always inspects dynamic dependencies, so its summary line no longer
  carries the constant `dynamic-dependencies=checked` token.
- **REQ-04.** `INSTALL.md` states "JIT supports Linux only (`@/charter/D-33`)" in its introduction,
  the one installation document.
- **REQ-05.** No test that runs on Linux is deleted or weakened. One test is deleted with its
  non-Linux branch:
  `storage/repository_state_store_tests.rs::test_windows_metadata_identity_distinguishes_equal_size_files_and_directories`,
  compiled only for Windows. `SearchError::RipgrepNotInstalled` drops two installation hints for
  other systems; its assertion follows.

## Checks

`./scripts/cargo-ci.sh` passed in each part's worktree on the merge base it landed on;
`scripts/rust-build-budget.sh --self-test` and `scripts/workflow-contract-selftest.sh` passed for
part B.
