//! Zed extension for Nabi: starts `nabils`, the Nabi language server,
//! and hands it `lsp.nabils.settings` as its `nabi` settings section.

use zed_extension_api::{
    self as zed, LanguageServerId, Result,
    serde_json::{Map, Value},
    settings::LspSettings,
};

const SERVER: &str = "nabils";

/// The settings section nabils asks for in `workspace/configuration`.
const SECTION: &str = "nabi";

struct Nabi;

impl zed::Extension for Nabi {
    fn new() -> Self {
        Nabi
    }

    fn language_server_command(
        &mut self,
        _id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        // lsp.nabils.binary in settings wins over PATH.
        let binary = LspSettings::for_worktree(SERVER, worktree)
            .ok()
            .and_then(|s| s.binary);
        let (path, args, env) = match binary {
            Some(b) => (b.path, b.arguments, b.env),
            None => (None, None, None),
        };

        let command = match path {
            Some(p) => p,
            None => worktree.which(SERVER).ok_or_else(|| {
                format!(
                    "{SERVER} not found on PATH. Install the Nabi toolchain \
                     (https://nabi-lang.org/download) so {SERVER} is on PATH, \
                     or set lsp.{SERVER}.binary.path in Zed settings."
                )
            })?,
        };

        // Settings env overrides the login shell's.
        let env = env.unwrap_or_default();
        let mut env_vars = worktree.shell_env();
        env_vars.retain(|(k, _)| !env.contains_key(k));
        env_vars.extend(env);

        Ok(zed::Command {
            command,
            args: args.unwrap_or_default(),
            env: env_vars,
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<Value>> {
        // initialization_options win; else the settings, so nabils has
        // them before it first asks.
        let lsp = LspSettings::for_worktree(SERVER, worktree).ok();
        Ok(lsp.and_then(|s| s.initialization_options.or(s.settings)))
    }

    fn language_server_workspace_configuration(
        &mut self,
        _id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<Value>> {
        // Zed answers a `workspace/configuration` item with the key named
        // by its section, so the settings go under `nabi`.
        Ok(LspSettings::for_worktree(SERVER, worktree)
            .ok()
            .and_then(|s| s.settings)
            .map(section))
    }
}

/// `settings` under the `nabi` key, unless they are there already.
fn section(settings: Value) -> Value {
    if settings.get(SECTION).is_some_and(Value::is_object) {
        return settings;
    }
    let mut out = Map::new();
    out.insert(SECTION.to_owned(), settings);
    Value::Object(out)
}

zed::register_extension!(Nabi);

#[cfg(test)]
mod tests {
    use super::*;
    use zed_extension_api::serde_json::json;

    #[test]
    fn section_wraps_bare_settings() {
        let bare = json!({"checkOn": "save"});
        assert_eq!(section(bare), json!({"nabi": {"checkOn": "save"}}));
    }

    #[test]
    fn section_keeps_wrapped_settings() {
        let wrapped = json!({"nabi": {"inlayHints": false}});
        assert_eq!(section(wrapped.clone()), wrapped);
    }
}
