use schemars::JsonSchema;
use serde::Deserialize;

/// User-facing settings for the mcp-grimoire extension.
///
/// All fields are optional: they are only needed when the project has no
/// `.mcp-grimoire.yml` file. When that file exists, it takes priority and these
/// settings are ignored.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct GrimoireSettings {
    /// Paths to index, relative to the project root (e.g. `["doc/", "app/"]`).
    pub paths: Option<Vec<String>>,
    /// Ollama base URL (default: `http://localhost:11434`).
    pub ollama_host: Option<String>,
    /// Embedding model name (default: `nomic-embed-text`).
    pub ollama_model: Option<String>,
    /// Maximum number of results returned per query (default: `5`).
    pub top_k: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_full_settings() {
        let json = serde_json::json!({
            "paths": ["doc/", "app/"],
            "ollama_host": "http://localhost:11434",
            "ollama_model": "nomic-embed-text",
            "top_k": 10
        });
        let s: GrimoireSettings = serde_json::from_value(json).unwrap();
        assert_eq!(s.paths.unwrap(), vec!["doc/", "app/"]);
        assert_eq!(s.top_k.unwrap(), 10);
    }

    #[test]
    fn deserializes_empty_settings() {
        let s: GrimoireSettings = serde_json::from_value(serde_json::json!({})).unwrap();
        assert!(s.paths.is_none());
        assert!(s.top_k.is_none());
    }
}
