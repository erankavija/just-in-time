//! Success responses and human renderings of the `jit config` leaves.
//!
//! Each response wraps the command-layer result it reports. A non-`transparent`
//! newtype serializes as its contents and takes its schema name from the wrapper.

use super::{render_config_get_value, render_config_snapshot, HumanRender, OutputMode};
use crate::commands::ConfigGetOutcome;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

/// `jit config show`: the effective-configuration snapshot.
#[derive(Serialize, JsonSchema)]
pub struct ConfigShowResponse(pub Value);

impl HumanRender for ConfigShowResponse {
    fn render_human(&self, _: OutputMode) -> String {
        format!(
            "Effective Configuration:\n\n{}",
            render_config_snapshot(&self.0)
        )
    }
}

/// `jit config get <key>`: the value resolved at the key.
#[derive(Serialize, JsonSchema)]
pub struct ConfigGetResponse(pub ConfigGetOutcome);

impl HumanRender for ConfigGetResponse {
    fn render_human(&self, _: OutputMode) -> String {
        format!("{}\n", render_config_get_value(&self.0.value))
    }
}
