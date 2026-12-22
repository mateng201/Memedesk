//! Safe MCP client configuration discovery, snippet generation, backup, and
//! JSON merge writer for Cursor, Claude Desktop, and Antigravity.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::engine::atomic_write;

#[derive(Debug, Clone, Serialize)]
pub struct ClientTargetInfo {
    pub id: String,
    pub name: String,
    pub config_path: String,
    pub exists: bool,
    pub configured: bool,
    pub current_transport: Option<String>,
    pub snippet_stdio: String,
    pub snippet_http: String,
}

pub fn detect_client_paths() -> Vec<(&'static str, &'static str, Option<PathBuf>)> {
    let home = dirs::home_dir();
    let config = dirs::config_dir();

    let cursor = home.as_ref().map(|h| h.join(".cursor").join("mcp.json"));

    let claude = if cfg!(target_os = "macos") {
        home.as_ref().map(|h| {
            h.join("Library")
                .join("Application Support")
                .join("Claude")
                .join("claude_desktop_config.json")
        })
    } else {
        config
            .as_ref()
            .map(|c| c.join("Claude").join("claude_desktop_config.json"))
    };

    let antigravity = home.as_ref().map(|h| {
        let v2_dir = h.join(".gemini").join("config");
        let legacy = h
            .join(".gemini")
            .join("antigravity")
            .join("mcp_config.json");
        if v2_dir.is_dir() || !legacy.exists() {
            v2_dir.join("mcp_config.json")
        } else {
            legacy
        }
    });

    vec![
        ("cursor", "Cursor", cursor),
        ("claude", "Claude Desktop", claude),
        ("antigravity", "Antigravity", antigravity),
    ]
}

pub fn build_meme_server_entry(
    transport: &str,
    meme_bin: &str,
    http_port: u16,
    use_hf_mirror: bool,
    index_name: Option<&str>,
) -> Value {
    if transport == "http" {
        json!({
            "url": format!("http://127.0.0.1:{http_port}/mcp")
        })
    } else {
        let mut args: Vec<String> = Vec::new();
        if let Some(idx) = index_name
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "index")
        {
            args.push("--index".to_owned());
            args.push(idx.to_owned());
        }
        args.push("mcp".to_owned());

        let mut obj = Map::new();
        obj.insert("command".to_owned(), json!(meme_bin));
        obj.insert("args".to_owned(), json!(args));
        if use_hf_mirror {
            obj.insert(
                "env".to_owned(),
                json!({ "HF_ENDPOINT": "https://hf-mirror.com" }),
            );
        }
        Value::Object(obj)
    }
}

pub fn build_client_snippet(
    transport: &str,
    meme_bin: &str,
    http_port: u16,
    use_hf_mirror: bool,
    index_name: Option<&str>,
) -> String {
    let entry = build_meme_server_entry(transport, meme_bin, http_port, use_hf_mirror, index_name);
    let wrapper = json!({
        "mcpServers": {
            "meme": entry
        }
    });
    serde_json::to_string_pretty(&wrapper).unwrap_or_default()
}

pub fn current_meme_transport(path: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(path).ok()?;
    let val = serde_json::from_str::<Value>(&raw).ok()?;
    let server = val.get("mcpServers")?.get("meme")?;
    if server.get("url").and_then(Value::as_str).is_some() {
        Some("http".to_owned())
    } else if server.get("command").and_then(Value::as_str).is_some() {
        Some("stdio".to_owned())
    } else {
        None
    }
}

pub fn is_meme_configured(path: &Path) -> bool {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return false;
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    val.get("mcpServers").and_then(|s| s.get("meme")).is_some()
}

pub fn list_client_targets(
    meme_bin: &str,
    http_port: u16,
    use_hf_mirror: bool,
    index_name: Option<&str>,
) -> Vec<ClientTargetInfo> {
    let snippet_stdio =
        build_client_snippet("stdio", meme_bin, http_port, use_hf_mirror, index_name);
    let snippet_http = build_client_snippet("http", meme_bin, http_port, use_hf_mirror, index_name);

    detect_client_paths()
        .into_iter()
        .map(|(id, name, path_opt)| {
            let exists = path_opt.as_ref().is_some_and(|p| p.is_file());
            let configured = path_opt.as_ref().is_some_and(|p| is_meme_configured(p));
            let current_transport = path_opt.as_ref().and_then(|p| current_meme_transport(p));
            ClientTargetInfo {
                id: id.to_owned(),
                name: name.to_owned(),
                config_path: path_opt
                    .map_or_else(|| "Unknown".to_owned(), |p| p.display().to_string()),
                exists,
                configured,
                current_transport,
                snippet_stdio: snippet_stdio.clone(),
                snippet_http: snippet_http.clone(),
            }
        })
        .collect()
}

pub fn write_meme_config_to_file(
    path: &Path,
    transport: &str,
    meme_bin: &str,
    http_port: u16,
    use_hf_mirror: bool,
    index_name: Option<&str>,
) -> Result<Option<PathBuf>, String> {
    if !matches!(transport, "stdio" | "http") {
        return Err("Transport must be stdio or http".to_owned());
    }
    let mut root: Value = if path.is_file() {
        let metadata = std::fs::metadata(path).map_err(|e| format!("inspect config: {e}"))?;
        if metadata.len() > 4 * 1024 * 1024 {
            return Err("Existing config exceeds the 4 MiB safety limit".to_owned());
        }
        let raw = std::fs::read_to_string(path).map_err(|e| format!("read config: {e}"))?;
        if raw.trim().is_empty() {
            json!({})
        } else {
            serde_json::from_str(&raw)
                .map_err(|e| format!("Existing JSON in {} is invalid: {e}", path.display()))?
        }
    } else {
        json!({})
    };

    let root_obj = root
        .as_object_mut()
        .ok_or_else(|| "Root JSON value must be an object".to_owned())?;

    let servers_val = root_obj
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()));
    let servers_obj = servers_val
        .as_object_mut()
        .ok_or_else(|| "`mcpServers` in existing config is not an object".to_owned())?;

    let backup_path = if path.is_file() {
        let bak = path.with_extension("json.bak");
        if !bak.exists() {
            std::fs::copy(path, &bak).map_err(|e| format!("backup failed: {e}"))?;
        }
        Some(bak)
    } else {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create dir: {e}"))?;
        }
        None
    };

    let entry = build_meme_server_entry(transport, meme_bin, http_port, use_hf_mirror, index_name);
    servers_obj.insert("meme".to_owned(), entry);

    let pretty = serde_json::to_string_pretty(&root).map_err(|e| format!("serialize: {e}"))?;
    atomic_write(path, format!("{pretty}\n").as_bytes())
        .map_err(|e| format!("write config: {e}"))?;
    Ok(backup_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_existing_mcp_servers_with_backup() {
        let dir = std::env::temp_dir().join(format!("memedesk-mcp-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cfg = dir.join("mcp.json");
        std::fs::write(
            &cfg,
            r#"{"mcpServers":{"other":{"command":"echo","args":["hi"]}},"theme":"dark"}"#,
        )
        .unwrap();

        let bak = write_meme_config_to_file(
            &cfg,
            "stdio",
            "C:\\bin\\meme.exe",
            8181,
            true,
            Some("notes"),
        )
        .unwrap();
        assert!(bak.is_some());
        let bak_path = bak.unwrap();
        assert!(bak_path.is_file());
        let original_backup = std::fs::read_to_string(&bak_path).unwrap();
        assert_eq!(current_meme_transport(&cfg).as_deref(), Some("stdio"));

        // Second write (switching to HTTP) must preserve the initial original backup
        let bak2 = write_meme_config_to_file(
            &cfg,
            "http",
            "C:\\bin\\meme.exe",
            18181,
            true,
            Some("notes"),
        )
        .unwrap();
        assert_eq!(bak2.as_deref(), Some(bak_path.as_path()));
        assert_eq!(std::fs::read_to_string(&bak_path).unwrap(), original_backup);
        assert_eq!(current_meme_transport(&cfg).as_deref(), Some("http"));

        let updated: Value = serde_json::from_str(&std::fs::read_to_string(&cfg).unwrap()).unwrap();
        assert_eq!(updated["theme"], "dark");
        assert_eq!(updated["mcpServers"]["other"]["command"], "echo");
        assert_eq!(
            updated["mcpServers"]["meme"]["url"],
            "http://127.0.0.1:18181/mcp"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_mcp_transport_does_not_modify_config() {
        let dir = std::env::temp_dir().join(format!("memedesk-invalid-mcp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cfg = dir.join("mcp.json");
        std::fs::write(&cfg, "{\"keep\":true}").unwrap();
        assert!(write_meme_config_to_file(&cfg, "invalid", "meme", 8181, false, None).is_err());
        assert_eq!(std::fs::read_to_string(&cfg).unwrap(), "{\"keep\":true}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
