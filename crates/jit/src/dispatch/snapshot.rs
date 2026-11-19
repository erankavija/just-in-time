//! `jit snapshot export` handler.

use super::{CommandContext, HandlerResult, HandlerStore, Outcome};
use crate::cli::{SnapshotCommands, SnapshotExportArgs};
use crate::domain::identity::IssueIdPrefix;
use crate::domain::issue_scope::IssueScope;
use crate::output::snapshot::SnapshotExportResponse;
use crate::snapshot::SnapshotFormat;
use anyhow::Context;
use std::path::Path;

fn export<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    args: SnapshotExportArgs,
) -> HandlerResult<SnapshotExportResponse> {
    let snapshot_scope = args
        .scope
        .parse::<IssueScope<IssueIdPrefix>>()?
        .resolve(|prefix| ctx.executor.issues().resolve_issue_id(prefix))?;
    let snapshot_format = SnapshotFormat::parse(&args.format)
        .with_context(|| format!("Invalid format: {}", args.format))?;
    let source_mode = ctx.executor.snapshots().determine_snapshot_source_mode(
        args.at.as_deref(),
        args.working_tree,
        args.committed_only,
    )?;

    if !args.force {
        ctx.executor.validation().validate_silent()?;
    }

    let (result, warnings) = ctx.executor.snapshots().export_snapshot(
        &std::env::current_dir()?,
        &snapshot_scope,
        &source_mode,
        &snapshot_format,
        args.out.as_deref().map(Path::new),
    )?;
    let message = format!("Exported {} issues to {}", result.issue_count, result.path);

    Ok(Outcome::success_with(SnapshotExportResponse(result), message).with_warnings(warnings))
}

command_group! {
    command: SnapshotCommands,
    storage: [HandlerStore],
    leaves: {
        "snapshot_export" => SnapshotCommands::Export(args) => export(args)
            raises [AlreadyExists, RetryableConflict] -> SnapshotExportResponse,
    }
}

#[cfg(test)]
mod tests {
    use super::output_schema;

    #[test]
    fn test_snapshot_export_registers_output_owned_response_schema() {
        let schema = output_schema("snapshot_export").unwrap();

        assert_eq!(schema.success, "SnapshotExportResponse");
    }
}
