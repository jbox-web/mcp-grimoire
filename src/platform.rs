/// Version of `mcp-grimoire-server` to download. Must be updated when releasing a new server version.
pub const SERVER_VERSION: &str = "v0.1.0";

/// GitHub repository hosting `mcp-grimoire-server` releases.
pub const SERVER_REPO: &str = "nicoladmin/mcp-grimoire-server";

/// Selects the download URL of the asset named `name` from `(name, url)` pairs.
///
/// # Errors
///
/// Returns an error naming the asset if no matching entry is found.
pub fn select_asset_url<'a>(assets: &[(&'a str, &'a str)], name: &str) -> Result<&'a str, String> {
    assets
        .iter()
        .find(|(asset_name, _)| *asset_name == name)
        .map(|(_, url)| *url)
        .ok_or_else(|| format!("Release asset not found: {name}"))
}

/// Returns the GitHub Release asset name for the given OS and architecture.
///
/// The asset name matches the naming convention used in `mcp-grimoire-server`
/// GitHub Releases (e.g. `mcp-grimoire-server-darwin-arm64`).
///
/// # Errors
///
/// Returns an error string if the platform combination is not supported.
pub fn asset_name(os: &str, arch: &str) -> Result<String, String> {
    match (os, arch) {
        ("macos", "aarch64") => Ok("mcp-grimoire-server-darwin-arm64".to_string()),
        ("macos", "x86_64") => Ok("mcp-grimoire-server-darwin-x86_64".to_string()),
        ("linux", "aarch64") => Ok("mcp-grimoire-server-linux-arm64".to_string()),
        ("linux", "x86_64") => Ok("mcp-grimoire-server-linux-x86_64".to_string()),
        _ => Err(format!("Unsupported platform: {os}-{arch}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_arm64() {
        assert_eq!(asset_name("macos", "aarch64").unwrap(), "mcp-grimoire-server-darwin-arm64");
    }

    #[test]
    fn macos_x86_64() {
        assert_eq!(asset_name("macos", "x86_64").unwrap(), "mcp-grimoire-server-darwin-x86_64");
    }

    #[test]
    fn linux_arm64() {
        assert_eq!(asset_name("linux", "aarch64").unwrap(), "mcp-grimoire-server-linux-arm64");
    }

    #[test]
    fn linux_x86_64() {
        assert_eq!(asset_name("linux", "x86_64").unwrap(), "mcp-grimoire-server-linux-x86_64");
    }

    #[test]
    fn unsupported_returns_error() {
        assert!(asset_name("windows", "x86_64").is_err());
        assert!(asset_name("macos", "x86").is_err());
    }

    #[test]
    fn select_asset_url_returns_matching_url() {
        let assets = [
            ("mcp-grimoire-server-linux-x86_64", "https://example.com/linux"),
            ("mcp-grimoire-server-darwin-arm64", "https://example.com/darwin"),
        ];
        let url = select_asset_url(&assets, "mcp-grimoire-server-darwin-arm64").unwrap();
        assert_eq!(url, "https://example.com/darwin");
    }

    #[test]
    fn select_asset_url_errors_when_asset_missing() {
        let assets = [("other-asset", "https://example.com/other")];
        let result = select_asset_url(&assets, "mcp-grimoire-server-darwin-arm64");
        assert!(result.is_err());
        assert!(
            result.unwrap_err().contains("mcp-grimoire-server-darwin-arm64"),
            "error should name the missing asset"
        );
    }
}
