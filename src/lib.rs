use zed_extension_api::settings::LspSettings;
use zed_extension_api::{self as zed, serde_json, Command, LanguageServerId, Result, Worktree};

const MISSING: &str = "jpm is not on PATH. Install it from \
    https://github.com/java-package-manager/jpm and start Zed again, or set `lsp.jpm.binary.path`";

struct Jpm;

impl zed::Extension for Jpm {
    fn new() -> Self {
        Jpm
    }

    fn language_server_command(&mut self, id: &LanguageServerId, worktree: &Worktree) -> Result<Command> {
        let configured = LspSettings::for_worktree(id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.binary);
        let (path, arguments, env) = match configured {
            Some(binary) => (binary.path, binary.arguments, binary.env),
            None => (None, None, None),
        };
        Ok(Command {
            command: path.or_else(|| worktree.which("jpm")).ok_or(MISSING)?,
            args: arguments.unwrap_or_else(|| vec!["lsp".into()]),
            env: worktree
                .shell_env()
                .into_iter()
                .chain(env.into_iter().flatten())
                .collect(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _id: &LanguageServerId,
        _worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        Ok(Some(serde_json::json!({ "eclipseFiles": true })))
    }
}

zed::register_extension!(Jpm);
