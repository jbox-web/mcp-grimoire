use crate::settings::GrimoireSettings;

/// Name of the config file auto-detected in the project root.
pub const CONFIG_FILENAME: &str = ".mcp-grimoire.yml";

/// Name of the generated config file written to the extension work directory.
pub const GENERATED_CONFIG: &str = "generated-config.yml";

/// Wraps a string in YAML single quotes, escaping embedded single quotes as `''`.
fn yaml_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Generates a `.mcp-grimoire.yml` YAML string from the given settings.
///
/// Uses sensible defaults for any missing fields.
/// All string values are single-quoted to prevent YAML injection.
pub fn generate_yaml(settings: &GrimoireSettings) -> String {
    let default_paths = vec!["doc/".to_string()];
    let paths = settings.paths.as_deref().unwrap_or(&default_paths);
    let host = settings
        .ollama_host
        .as_deref()
        .unwrap_or("http://localhost:11434");
    let model = settings
        .ollama_model
        .as_deref()
        .unwrap_or("nomic-embed-text");
    let top_k = settings.top_k.unwrap_or(5);

    let mut yaml = String::new();
    if paths.is_empty() {
        yaml.push_str("paths: []\n");
    } else {
        yaml.push_str("paths:\n");
        for path in paths {
            yaml.push_str(&format!("  - {}\n", yaml_quote(path)));
        }
    }
    yaml.push_str(&format!(
        "ollama:\n  host: {}\n  model: {}\nsearch:\n  top_k: {top_k}\n",
        yaml_quote(host),
        yaml_quote(model),
    ));
    yaml
}

/// Returns the absolute path to a project-level `.mcp-grimoire.yml`.
///
/// Existence is checked by the caller through the Zed worktree API, since
/// the project root is not mounted in the extension's WASM sandbox.
pub fn project_config_path(project_root: &str) -> String {
    format!("{project_root}/{CONFIG_FILENAME}")
}

/// Generates a config file from `settings` and writes it to `work_dir`.
///
/// Used as a fallback when no project-level `.mcp-grimoire.yml` exists.
///
/// # Errors
///
/// Returns an error if `settings` is `None`, if any path is absolute,
/// or if the generated config cannot be written to disk.
pub fn generate_config_file(
    work_dir: &str,
    settings: Option<GrimoireSettings>,
) -> Result<String, String> {
    let settings =
        settings.ok_or("No .mcp-grimoire.yml found and no settings configured in Zed")?;

    if let Some(ref paths) = settings.paths {
        for path in paths {
            if std::path::Path::new(path).is_absolute() {
                return Err(format!("path must be relative to the project root: {path}"));
            }
        }
    }

    let yaml = generate_yaml(&settings);
    let generated = format!("{work_dir}/{GENERATED_CONFIG}");
    std::fs::write(&generated, &yaml).map_err(|e| format!("Failed to write config: {e}"))?;
    Ok(generated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::GrimoireSettings;

    fn default_settings() -> GrimoireSettings {
        serde_json::from_value(serde_json::json!({
            "paths": ["doc/", "app/"],
            "ollama_host": "http://localhost:11434",
            "ollama_model": "nomic-embed-text",
            "top_k": 5
        }))
        .unwrap()
    }

    #[test]
    fn generate_yaml_contains_paths() {
        let yaml = generate_yaml(&default_settings());
        assert!(yaml.contains("  - 'doc/'"));
        assert!(yaml.contains("  - 'app/'"));
    }

    #[test]
    fn generate_yaml_contains_ollama_config() {
        let yaml = generate_yaml(&default_settings());
        assert!(yaml.contains("host: 'http://localhost:11434'"));
        assert!(yaml.contains("model: 'nomic-embed-text'"));
    }

    #[test]
    fn generate_yaml_applies_defaults_for_missing_fields() {
        let settings = serde_json::from_value(serde_json::json!({})).unwrap();
        let yaml = generate_yaml(&settings);
        assert!(yaml.contains("  - 'doc/'"));
        assert!(yaml.contains("host: 'http://localhost:11434'"));
        assert!(yaml.contains("top_k: 5"));
    }

    #[test]
    fn project_config_path_joins_root_and_filename() {
        let path = project_config_path("/some/project");
        assert_eq!(path, format!("/some/project/{CONFIG_FILENAME}"));
    }

    #[test]
    fn generate_config_file_writes_yaml_to_work_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let work_dir = tmp.path().to_str().unwrap();

        let result = generate_config_file(work_dir, Some(default_settings())).unwrap();
        assert!(result.ends_with(GENERATED_CONFIG));
        assert!(std::path::Path::new(&result).exists());
    }

    #[test]
    fn generate_config_file_errors_without_settings() {
        let tmp = tempfile::tempdir().unwrap();
        let work_dir = tmp.path().to_str().unwrap();
        assert!(generate_config_file(work_dir, None).is_err());
    }

    #[test]
    fn generate_config_file_rejects_absolute_paths_in_settings() {
        let tmp = tempfile::tempdir().unwrap();
        let work_dir = tmp.path().to_str().unwrap();
        let settings: GrimoireSettings = serde_json::from_value(serde_json::json!({
            "paths": ["/etc/passwd"]
        }))
        .unwrap();
        let result = generate_config_file(work_dir, Some(settings));
        assert!(result.is_err(), "expected error for absolute path");
        assert!(
            result.unwrap_err().contains("/etc/passwd"),
            "error should name the offending path"
        );
    }

    #[test]
    fn generate_yaml_empty_paths_produces_valid_yaml_list() {
        let settings: GrimoireSettings =
            serde_json::from_value(serde_json::json!({ "paths": [] })).unwrap();
        let yaml = generate_yaml(&settings);
        assert!(yaml.contains("paths: []"), "expected 'paths: []', got: {yaml}");
    }

    #[test]
    fn generate_yaml_quotes_paths_to_prevent_injection() {
        let settings: GrimoireSettings = serde_json::from_value(serde_json::json!({
            "paths": ["doc/\n  - /etc/passwd"]
        }))
        .unwrap();
        let yaml = generate_yaml(&settings);
        // The path must be wrapped in single quotes so the newline cannot
        // create a new YAML list entry — the content stays inside the scalar.
        assert!(
            yaml.contains("  - 'doc/"),
            "path not single-quoted: {yaml}"
        );
    }

    #[test]
    fn generate_yaml_escapes_single_quotes_in_host() {
        let settings: GrimoireSettings = serde_json::from_value(serde_json::json!({
            "ollama_host": "http://it's-host:11434"
        }))
        .unwrap();
        let yaml = generate_yaml(&settings);
        assert!(
            yaml.contains("host: 'http://it''s-host:11434'"),
            "quote not escaped: {yaml}"
        );
    }
}
