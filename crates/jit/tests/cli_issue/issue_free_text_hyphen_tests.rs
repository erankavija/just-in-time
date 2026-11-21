//! Free-text options of `issue create` and `issue update` accept a value that
//! starts with a hyphen (jit:e883614b); token options keep rejecting it.

use jit::test_cli::JitCli;

const BULLET: &str = "- Steward ruling";
const DOUBLE_HYPHEN: &str = "--not-a-flag";

fn field(repo: &JitCli, id: &str, name: &str) -> String {
    repo.run(["issue", "show", id, "--field", name])
        .unwrap()
        .trim_end()
        .to_owned()
}

#[test]
fn test_free_text_options_store_hyphen_leading_value_verbatim() {
    for value in [BULLET, DOUBLE_HYPHEN] {
        let repo = JitCli::initialised().unwrap();

        let created = repo
            .create_issue(["--title", value, "--description", value])
            .unwrap();

        assert_eq!(field(&repo, &created, "title"), value);
        assert_eq!(field(&repo, &created, "description"), value);

        let id = repo.create_issue(["--title", "Base"]).unwrap();
        repo.run(["issue", "update", &id, "--title", value])
            .unwrap();
        assert_eq!(field(&repo, &id, "title"), value);

        repo.run(["issue", "update", &id, "--description", value])
            .unwrap();
        assert_eq!(field(&repo, &id, "description"), value);

        repo.run(["issue", "update", &id, "--append-description", value])
            .unwrap();
        assert_eq!(
            field(&repo, &id, "description"),
            format!("{value}\n\n{value}")
        );
    }
}

#[test]
fn test_token_option_rejects_hyphen_leading_value() {
    let repo = JitCli::initialised().unwrap();
    let id = repo.create_issue(["--title", "Base"]).unwrap();

    let output = repo
        .command(["issue", "update", &id, "--assignee", "-agent:x"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2), "{output:?}");
}
