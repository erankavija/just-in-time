//! `jit config` handlers.

use super::{CommandContext, HandlerResult, HandlerStore, Outcome};
use crate::cli::ConfigCommands;
use crate::output::config::{ConfigGetResponse, ConfigShowResponse};

fn show<S: HandlerStore>(ctx: &CommandContext<'_, S>) -> HandlerResult<ConfigShowResponse> {
    Ok(Outcome::success_with(
        ConfigShowResponse(ctx.executor.config().effective_config_snapshot()?),
        "Effective configuration",
    ))
}

fn get<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    key: String,
) -> HandlerResult<ConfigGetResponse> {
    Ok(ConfigGetResponse(ctx.executor.config().get_config(&key)?).into())
}

command_group! {
    command: ConfigCommands,
    storage: [HandlerStore],
    leaves: {
        "config_show" => ConfigCommands::Show => show() -> ConfigShowResponse,
        "config_get" => ConfigCommands::Get { key } => get(key) -> ConfigGetResponse,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_registered_output_schema_config_leaves_name_their_response_types() {
        let expected = [
            ("config_show", "ConfigShowResponse"),
            ("config_get", "ConfigGetResponse"),
        ];

        for (path, response) in expected {
            let registered = crate::dispatch::registered_output_schema(path).unwrap();
            assert_eq!(registered.success, response, "leaf {path}");
        }
    }
}
