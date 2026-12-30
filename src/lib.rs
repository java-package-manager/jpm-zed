mod download;

use zed_extension_api::settings::LspSettings;
use zed_extension_api::{self as zed, serde_json, Command, LanguageServerId, Result, Worktree};

struct Jpm {
    downloaded: Option<String>,
}

impl zed::Extension for Jpm {
    fn new() -> Self {
        Jpm { downloaded: None }
    }

    fn language_server_command(&mut self, id: &LanguageServerId, worktree: &Worktree) -> Result<Command> {
        let configured = LspSettings::for_worktree(id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.binary);
        let (path, arguments, env) = match configured {
            Some(binary) => (binary.path, binary.arguments, binary.env),
            None => (None, None, None),
        };
        let command = match path.or_else(|| worktree.which("jpm")) {
            Some(own) => own,
            None => self.downloaded(id)?,
        };
        Ok(Command {
            command,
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

impl Jpm {
    fn downloaded(&mut self, id: &LanguageServerId) -> Result<String> {
        if self.downloaded.is_none() {
            self.downloaded = Some(download::jpm(id)?);
        }
        Ok(self.downloaded.clone().unwrap_or_default())
    }
}

zed::register_extension!(Jpm);
