use super::{
    FieldProjection, HumanRender, OutputMode, WorktreeExecResponse, WorktreeListResponse,
    WorktreeStoreDivergenceResponse,
};
use crate::commands::worktree::WorktreeInfo;

/// Worktree information or its selected top-level field.
#[derive(serde::Serialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum WorktreeInfoOutput {
    Info(WorktreeInfo),
    Projection(FieldProjection),
}

impl HumanRender for WorktreeInfoOutput {
    fn render_human(&self, mode: OutputMode) -> String {
        match self {
            Self::Info(info) => info.render_human(mode),
            Self::Projection(projection) => projection.render_human(mode),
        }
    }
}

impl HumanRender for WorktreeInfo {
    fn render_human(&self, _: OutputMode) -> String {
        let kind = match self.is_main_worktree {
            Some(true) => "main worktree",
            Some(false) => "secondary worktree",
            None => "none",
        };
        let worktree_id = self
            .worktree_id
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_else(|| "none".to_string());
        let branch = self.branch.as_deref().unwrap_or("none");
        let root_path = self.root_path.as_deref().unwrap_or("none");
        let common_dir = self.common_dir.as_deref().unwrap_or("none");
        let control_plane = self.control_plane.as_deref().unwrap_or("none");
        let identity_file = self.identity_file.as_deref().unwrap_or("none");
        format!(
            "Worktree Information:\n  ID:         {worktree_id}\n  Branch:     {branch}\n  Root:       {root_path}\n  Data root:  {}\n  Code root:  {}\n  Type:       {kind}\n  Common dir: {common_dir}\n  Control:    {control_plane}\n  Identity:   {identity_file}\n",
            self.data_root, self.code_root
        )
    }
}

impl HumanRender for WorktreeListResponse {
    fn render_human(&self, _: OutputMode) -> String {
        let header = format!(
            "{:<16} {:<25} {:<50} {:>6}\n{}\n",
            "WORKTREE ID",
            "BRANCH",
            "PATH",
            "CLAIMS",
            "-".repeat(100)
        );
        self.items.iter().fold(header, |text, entry| {
            format!(
                "{text}{:<16} {:<25} {:<50} {:>6}\n",
                entry.worktree_id, entry.branch, entry.path, entry.active_claims
            )
        })
    }
}

impl HumanRender for WorktreeStoreDivergenceResponse {
    fn render_human(&self, _: OutputMode) -> String {
        let header = format!(
            "Checkout store:  {}\nReference store: {}\n\n",
            self.extras.checkout_store,
            self.extras
                .reference_store
                .as_deref()
                .unwrap_or("none (this checkout has no other store to compare against)")
        );
        if self.items.is_empty() {
            format!("{header}No divergent records.\n")
        } else {
            let table = self.items.iter().fold(
                format!(
                    "{header}{:<8} {:<16} ID\n{}\n",
                    "RECORD",
                    "CLASS",
                    "-".repeat(72)
                ),
                |text, entry| {
                    format!(
                        "{text}{:<8} {:<16} {}\n",
                        entry.record.as_str(),
                        entry.class.as_str(),
                        entry.id
                    )
                },
            );
            format!("{table}\n{} divergence(s)\n", self.items.len())
        }
    }
}

impl HumanRender for WorktreeExecResponse {
    fn render_human(&self, _: OutputMode) -> String {
        match *self {}
    }
}
