use zed_extension_api::{
    self as zed, serde_json, Command, ContextServerConfiguration, ContextServerId, Project, Result,
};
use zed::settings::ContextServerSettings;

mod binary;
mod config;
mod platform;
mod settings;

use settings::GrimoireSettings;

struct GrimoireExtension;

/// Resolves the `mcp-grimoire-server` binary path.
///
/// Prefers a system-installed binary, then a previously downloaded one.
/// If neither is found, downloads from GitHub Releases for the current platform.
///
/// # Errors
///
/// Returns an error if the platform is unsupported or the download fails.
fn resolve_binary(work_dir: &str) -> Result<String> {
    if let Some(path) = binary::system_path() {
        return Ok(path);
    }

    if let Some(path) = binary::local_path(work_dir) {
        return Ok(path);
    }

    let (os, arch) = zed::current_platform();
    let os_str = match os {
        zed::Os::Mac => "macos",
        zed::Os::Linux => "linux",
        zed::Os::Windows => return Err("Unsupported platform: Windows".into()),
    };
    let arch_str = match arch {
        zed::Architecture::Aarch64 => "aarch64",
        zed::Architecture::X8664 => "x86_64",
        zed::Architecture::X86 => return Err("Unsupported architecture: x86".into()),
    };

    let asset_name = platform::asset_name(os_str, arch_str)?;

    let release = zed::github_release_by_tag_name(platform::SERVER_REPO, platform::SERVER_VERSION)?;
    let assets: Vec<(&str, &str)> = release
        .assets
        .iter()
        .map(|a| (a.name.as_str(), a.download_url.as_str()))
        .collect();
    let url = platform::select_asset_url(&assets, &asset_name)?;

    zed::download_file(url, binary::BINARY_NAME, zed::DownloadedFileType::Uncompressed)
        .map_err(|e| format!("Failed to download mcp-grimoire-server: {e}"))?;
    zed::make_file_executable(binary::BINARY_NAME)
        .map_err(|e| format!("Failed to make binary executable: {e}"))?;

    Ok(format!("{work_dir}/{}", binary::BINARY_NAME))
}

impl zed::Extension for GrimoireExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        // Zed pins the WASI CWD to the extension's working directory ($PWD) and
        // forbids chdir, so current_dir() is the extension work dir — the same
        // base download_file writes to and where generated configs are stored.
        let work_dir = std::env::current_dir()
            .map_err(|e| e.to_string())?
            .to_str()
            .ok_or("work directory path contains invalid UTF-8")?
            .to_string();

        let binary = resolve_binary(&work_dir)?;

        let settings = ContextServerSettings::for_project("mcp-grimoire", project)?
            .settings
            .map(serde_json::from_value::<GrimoireSettings>)
            .transpose()
            .map_err(|e| e.to_string())?;

        // Project only exposes worktree IDs, not Worktree objects.
        // SAFETY: the id comes from project.worktree_ids(), so it is a valid
        // worktree handle owned by the host for the duration of this call.
        let worktree = project
            .worktree_ids()
            .first()
            .map(|&id| unsafe { zed::Worktree::from_handle(id as u32) });

        // Detection goes through the worktree API rather than std::fs: the
        // project root is not mounted in the extension's WASM sandbox, so
        // Path::exists() on it would always report false.
        let config_path = match &worktree {
            Some(wt) if wt.read_text_file(config::CONFIG_FILENAME).is_ok() => {
                config::project_config_path(&wt.root_path())
            }
            _ => config::generate_config_file(&work_dir, settings)?,
        };

        Ok(Command {
            command: binary,
            args: vec![
                "serve".into(),
                "--stdio".into(),
                "--config".into(),
                config_path,
            ],
            env: vec![],
        })
    }

    fn context_server_configuration(
        &mut self,
        _server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        let installation_instructions =
            include_str!("../configuration/installation_instructions.md").to_string();
        let default_settings =
            include_str!("../configuration/default_settings.jsonc").to_string();
        let settings_schema =
            serde_json::to_string(&schemars::schema_for!(GrimoireSettings))
                .map_err(|e| e.to_string())?;

        Ok(Some(ContextServerConfiguration {
            installation_instructions,
            default_settings,
            settings_schema,
        }))
    }
}

zed::register_extension!(GrimoireExtension);
