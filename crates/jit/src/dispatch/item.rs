//! `jit item` handlers.

use super::{count_message, CommandContext, HandlerResult, HandlerStore, Outcome};
use crate::cli::ItemCommands;
use crate::commands::{ItemListResult, ItemShowResult};

fn list<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    kind: Option<String>,
) -> HandlerResult<ItemListResult> {
    let response = ctx.executor.items().list_items(kind.as_deref())?;
    let message = count_message(response.count(), "Found ", " item(s)");
    Ok(Outcome::success_with(response, message))
}

fn search<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    query: String,
    kind: Option<String>,
) -> HandlerResult<ItemListResult> {
    let response = ctx.executor.items().search_items(&query, kind.as_deref())?;
    let message = count_message(response.count(), "Found ", " item(s)");
    Ok(Outcome::success_with(response, message))
}

fn show<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    qualified_id: String,
) -> HandlerResult<ItemShowResult> {
    Ok(ctx.executor.items().show_item(&qualified_id)?.into())
}

command_group! {
    command: ItemCommands,
    storage: [HandlerStore],
    leaves: {
        "item_list" => ItemCommands::List { kind } => list(kind) raises [RetryableConflict] -> ItemListResult,
        "item_search" => ItemCommands::Search { query, kind } => search(query, kind) raises [RetryableConflict] -> ItemListResult,
        "item_show" => ItemCommands::Show { qualified_id } => show(qualified_id) raises [RetryableConflict] -> ItemShowResult,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::test_helpers::{
        memory_executor_declaring, seed_issue, MemoryDeclarations,
    };
    use crate::output::failure::classify;
    use crate::output::{ErrorCode, OutputMode, RunStatus};
    use crate::storage::InMemoryStorage;

    fn run_with_config(
        config: &str,
        command: ItemCommands,
        json: bool,
    ) -> anyhow::Result<RunStatus> {
        let executor = memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(config),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let ctx = CommandContext {
            executor: &executor,
            mode: OutputMode { json, quiet: false },
        };
        dispatch(command, &ctx, &mut Vec::new(), &mut Vec::new())
    }

    #[test]
    fn test_dispatch_list_malformed_config_returns_invalid_argument_in_json_and_human() {
        for json in [true, false] {
            let error = run_with_config(
                "not = valid = toml\n",
                ItemCommands::List { kind: None },
                json,
            )
            .unwrap_err();

            assert_eq!(classify(&error).error.code, ErrorCode::InvalidArgument);
        }
    }

    #[test]
    fn test_dispatch_show_missing_item_returns_item_not_found_in_json_and_human() {
        for json in [true, false] {
            let error = run_with_config(
                "",
                ItemCommands::Show {
                    qualified_id: "@/invariant/absent".to_owned(),
                },
                json,
            )
            .unwrap_err();

            assert_eq!(classify(&error).error.code, ErrorCode::ItemNotFound);
        }
    }

    #[test]
    fn test_dispatch_show_caller_address_failure_reports_its_caller_error_code() {
        // Two issues share the `aaaabbbb` prefix, so it is ambiguous.
        let storage = InMemoryStorage::new();
        [0xaaaa_bbbb, 0xaaaa_bbbb | (1 << 32)]
            .into_iter()
            .for_each(|seed| {
                let mut issue =
                    crate::test_utils::fixture_issue("Shared prefix".into(), String::new());
                issue.id = crate::test_utils::issue_id(seed);
                seed_issue(&storage, issue);
            });
        let config = format!(
            "[project]\nname = \"acme\"\n\n{}",
            crate::test_utils::shipped_item_kind_tables(&["requirement"])
        );
        let executor = memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let ctx = CommandContext {
            executor: &executor,
            mode: OutputMode {
                json: true,
                quiet: false,
            },
        };
        let issue_command_code = |prefix: &str| {
            classify(&crate::dispatch::resolve_issue(&executor, prefix).unwrap_err())
                .error
                .code
        };

        [
            ("@/nope", ErrorCode::InvalidArgument),
            ("@/requirement/", ErrorCode::InvalidArgument),
            ("abc/REQ-01", issue_command_code("abc")),
            ("ffffffff/REQ-01", issue_command_code("ffffffff")),
            ("aaaabbbb/REQ-01", issue_command_code("aaaabbbb")),
            ("@other/requirement/REQ-01", ErrorCode::ItemNotFound),
        ]
        .into_iter()
        .for_each(|(address, code)| {
            let command = ItemCommands::Show {
                qualified_id: address.to_owned(),
            };
            let error = dispatch(command, &ctx, &mut Vec::new(), &mut Vec::new()).unwrap_err();
            let envelope = classify(&error);
            assert_eq!(envelope.error.code, code, "{address}: {error:#}");
            assert!(
                envelope.error.message.contains(&format!("'{address}'")),
                "{address}: {}",
                envelope.error.message
            );
        });
    }
}
