use std::fs;

use zed_extension_api::{
    self as zed, Architecture, Command, LanguageServerId, LanguageServerInstallationStatus, Os,
    Result, Worktree, serde_json, settings::LspSettings,
};

const SERVER: &str = "teacss";
const PROJECT_SHIM: &str = "node_modules/.bin/teacss";

struct Target {
    suffix: &'static str,
    windows: bool,
}

impl Target {
    fn current() -> Result<Self> {
        let (os, architecture) = zed::current_platform();
        let suffix = match (os, architecture) {
            (Os::Mac, Architecture::Aarch64) => "darwin-arm64",
            (Os::Mac, Architecture::X8664) => "darwin-x64",
            (Os::Linux, Architecture::Aarch64) => "linux-arm64-gnu",
            (Os::Linux, Architecture::X8664) => "linux-x64-gnu",
            (Os::Windows, Architecture::Aarch64) => "win32-arm64-msvc",
            (Os::Windows, Architecture::X8664) => "win32-x64-msvc",
            (_, Architecture::X86) => {
                return Err("teacss publishes no 32-bit x86 binary".to_owned());
            }
        };
        Ok(Self {
            suffix,
            windows: matches!(os, Os::Windows),
        })
    }

    fn exe(&self) -> &'static str {
        if self.windows { ".exe" } else { "" }
    }

    fn package(&self) -> String {
        format!("@teacss/command-{}", self.suffix)
    }
}

#[derive(Default)]
struct TeacssExtension {
    downloaded_binary: Option<String>,
}

impl TeacssExtension {
    fn binary_path(&mut self, id: &LanguageServerId, worktree: &Worktree) -> Result<String> {
        if worktree.read_text_file(PROJECT_SHIM).is_ok() {
            let cmd = if Target::current()?.windows {
                ".cmd"
            } else {
                ""
            };
            return Ok(format!("{}/{PROJECT_SHIM}{cmd}", worktree.root_path()));
        }
        if let Some(path) = worktree.which(SERVER) {
            return Ok(path);
        }
        if let Some(path) = &self.downloaded_binary
            && is_file(path)
        {
            return Ok(path.clone());
        }
        match self.download(id) {
            Ok(path) => {
                self.downloaded_binary = Some(path.clone());
                Ok(path)
            }
            Err(error) => {
                zed::set_language_server_installation_status(
                    id,
                    &LanguageServerInstallationStatus::Failed(error.clone()),
                );
                Err(format!(
                    "teacss not found: no {PROJECT_SHIM} in the project, no `teacss` on PATH, and the npm download failed ({error}). Install it with `npm install -D teacss`."
                ))
            }
        }
    }

    fn download(&self, id: &LanguageServerId) -> Result<String> {
        zed::set_language_server_installation_status(
            id,
            &LanguageServerInstallationStatus::CheckingForUpdate,
        );
        let target = Target::current()?;
        let package = target.package();
        let latest = zed::npm_package_latest_version(&package)?;
        if zed::npm_package_installed_version(&package)?.as_deref() != Some(latest.as_str()) {
            zed::set_language_server_installation_status(
                id,
                &LanguageServerInstallationStatus::Downloading,
            );
            zed::npm_install_package(&package, &latest)?;
        }
        let relative = format!("node_modules/{package}/teacss{}", target.exe());
        if !is_file(&relative) {
            return Err(format!("{package}@{latest} has no {relative}"));
        }
        zed::make_file_executable(&relative)?;
        zed::set_language_server_installation_status(id, &LanguageServerInstallationStatus::None);
        Ok(std::env::current_dir()
            .map(|dir| dir.join(&relative).to_string_lossy().into_owned())
            .unwrap_or(relative))
    }
}

fn is_file(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
}

impl zed::Extension for TeacssExtension {
    fn new() -> Self {
        Self::default()
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        Ok(Command {
            command: self.binary_path(id, worktree)?,
            args: vec!["lsp".to_owned()],
            env: worktree.shell_env(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        Ok(LspSettings::for_worktree(SERVER, worktree)?.initialization_options)
    }

    fn language_server_workspace_configuration(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        Ok(LspSettings::for_worktree(SERVER, worktree)?
            .settings
            .map(|settings| serde_json::json!({ SERVER: settings })))
    }
}

zed::register_extension!(TeacssExtension);
