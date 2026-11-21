use jit::cli::GraphCommands;
use jit::commands::GraphDepsTreeResponse;
use jit::dispatch::{graph::dispatch, CommandContext};
use jit::domain::Issue;
use jit::output::{HumanRender, OutputMode};
use jit::repository_state::VirtualPath;
use jit::test_harness::TestHarness;

#[test]
fn test_graph_deps_unlimited_renders_a_hundred_thousand_issue_chain_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let harness = TestHarness::new();
            let count = 100_000usize;
            let ids: Vec<_> = (1..=count)
                .map(|n| jit::test_utils::issue_id(n as u128))
                .collect();
            std::thread::scope(|scope| {
                for (batch, chunk) in ids.chunks(count / 4).enumerate() {
                    let harness = &harness;
                    let ids = &ids;
                    scope.spawn(move || {
                        for (offset, id) in chunk.iter().enumerate() {
                            let index = batch * (count / 4) + offset;
                            let mut issue =
                                Issue::draft(id.clone(), "Chain node".into(), String::new());
                            issue.dependencies = ids.get(index + 1).cloned().into_iter().collect();
                            harness.storage.add_repository_bytes(
                                VirtualPath::issue_record(id),
                                &serde_json::to_vec(&issue).unwrap(),
                            );
                        }
                    });
                }
            });
            let ctx = CommandContext {
                executor: &harness.executor,
                mode: OutputMode {
                    json: true,
                    quiet: false,
                },
            };
            let mut out = Vec::new();
            let mut err = Vec::new();
            dispatch(
                GraphCommands::Deps {
                    id: ids[0].to_string(),
                    depth: 0,
                },
                &ctx,
                &mut out,
                &mut err,
            )
            .unwrap();
            assert!(err.is_empty());
            let response: GraphDepsTreeResponse = serde_json::from_slice(&out).unwrap();
            assert_eq!(response.extras.summary.total, count - 1);
            assert_eq!(response.count(), count - 1);
            assert_eq!(response.items[count - 2].level as usize, count - 1);
            assert_eq!(response.items[count - 2].parent, Some(count - 3));
            let human = response.render_human(OutputMode {
                json: false,
                quiet: false,
            });
            assert_eq!(
                human
                    .lines()
                    .filter(|line| line.contains("Chain node"))
                    .count(),
                count - 1
            );
            assert!(human.lines().all(|line| line.len() < 160));
            assert!(human.contains(&format!("[level {}]", count - 1)));
        })
        .unwrap()
        .join()
        .unwrap();
}
