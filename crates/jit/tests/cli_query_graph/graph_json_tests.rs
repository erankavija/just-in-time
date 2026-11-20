use jit::test_cli::JitCli;
use jit::test_taxonomy::setup_test_repo_with_taxonomy;

/// Create a root issue and a dependent of it; returns `(root_id, dependent_id)`.
fn seed_root_and_dependent(cli: &JitCli) -> (String, String) {
    let root = cli.create_issue(["-t", "Root Task", "-d", "Desc"]).unwrap();
    let dependent = cli
        .create_issue(["-t", "Dependent Task", "-d", "Desc"])
        .unwrap();
    cli.run(["dep", "add", &dependent, &root]).unwrap();
    (root, dependent)
}

fn assert_indented_row_and_total(stdout: &str, id: &str) {
    let row = stdout
        .lines()
        .find(|line| line.contains(id))
        .unwrap_or_else(|| panic!("output lists {id}: {stdout}"));
    assert!(row.starts_with("  "), "row is indented: {row:?}");
    assert!(stdout.trim_end().ends_with("Total: 1"), "{stdout}");
}

#[test]
fn test_graph_rdeps_human_output_ends_with_total() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let (root, dependent) = seed_root_and_dependent(&cli);

    let stdout = cli.run(["graph", "rdeps", &root]).unwrap();

    assert_indented_row_and_total(&stdout, &dependent);
}
