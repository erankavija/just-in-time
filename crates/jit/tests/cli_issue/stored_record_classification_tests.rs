//! Stored-record decode failures remain typed across the library/binary boundary
//! and report the registered parse code in machine-readable CLI output.

#[test]
fn test_repository_index_parse_error_survives_anyhow_wrapping_as_public_type() {
    let source = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
    let error = anyhow::Error::new(jit::repository_state::RepositoryIndexError::Parse(source))
        .context("failed to load stored repository index");

    assert!(error
        .downcast_ref::<jit::repository_state::RepositoryIndexError>()
        .is_some());
}
