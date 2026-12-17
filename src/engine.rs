//! Core process orchestration, settings storage, official `meme` binary
//! discovery/download, and pure output parsers.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, broadcast};

const OFFICIAL_VERSION: &str = "1.0.0";
const DEFAULT_HF_MIRROR: &str = "https://hf-mirror.com";
const MAX_TASK_LOGS: usize = 300;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Milestones {
    pub added_collection: bool,
    pub ran_search: bool,
    pub pulled_models: bool,
    pub configured_mcp: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub use_hf_mirror: bool,
    pub force_cpu: bool,
    pub mcp_port: u16,
    pub index_name: Option<String>,
    pub custom_meme_bin: Option<String>,
    pub lang: String,
    pub milestones: Milestones,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            use_hf_mirror: true,
            force_cpu: false,
            mcp_port: 8181,
            index_name: None,
            custom_meme_bin: None,
            lang: "zh".to_owned(),
            milestones: Milestones::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CollectionInfo {
    pub name: String,
    pub uri: String,
    pub pattern: String,
    pub files: String,
    pub updated: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct StatusSummary {
    pub index_path: String,
    pub size: String,
    pub total_files: usize,
    pub vectors_embedded: usize,
    pub pending_vectors: usize,
    pub updated_ago: String,
    pub ast_status: String,
    pub ast_languages: String,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub docid: String,
    pub score: f64,
    pub file: String,
    pub line: Option<usize>,
    pub title: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DocContent {
    pub file: String,
    pub docid: String,
    pub body: String,
    pub line_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorCheck {
    pub level: String, // "ok" | "warn" | "err"
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport {
    pub checks: Vec<DoctorCheck>,
    pub next_steps: Vec<String>,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskEvent {
    pub job_id: u64,
    pub kind: String,
    pub status: String, // "running" | "done" | "error"
    pub line: String,
}

pub struct TaskState {
    pub running: bool,
    pub job_id: u64,
    pub kind: String,
    pub logs: VecDeque<String>,
    pub last_status: String,
}

impl Default for TaskState {
    fn default() -> Self {
        Self {
            running: false,
            job_id: 0,
            kind: String::new(),
            logs: VecDeque::with_capacity(MAX_TASK_LOGS),
            last_status: "idle".to_owned(),
        }
    }
}

pub struct McpDaemon {
    pub child: Option<Child>,
    pub port: u16,
    pub started_at: Option<Instant>,
}

impl Default for McpDaemon {
    fn default() -> Self {
        Self {
            child: None,
            port: 8181,
            started_at: None,
        }
    }
}

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub settings_path: PathBuf,
    pub mcp: Mutex<McpDaemon>,
    pub task: Mutex<TaskState>,
    pub task_tx: broadcast::Sender<TaskEvent>,
    pub http: reqwest::Client,
}

impl AppState {
    pub fn new(cli_index: Option<String>, cli_bin: Option<String>) -> Arc<Self> {
        let settings_path = default_settings_path();
        let mut settings = load_settings(&settings_path);
        if cli_index.is_some() {
            settings.index_name = cli_index;
        }
        if cli_bin.is_some() {
            settings.custom_meme_bin = cli_bin;
        }
        let (task_tx, _) = broadcast::channel(128);
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Arc::new(Self {
            settings: Mutex::new(settings),
            settings_path,
            mcp: Mutex::new(McpDaemon::default()),
            task: Mutex::new(TaskState::default()),
            task_tx,
            http,
        })
    }
}

pub fn default_settings_path() -> PathBuf {
    if let Some(dir) = std::env::var_os("MEME_DESK_CONFIG_DIR").filter(|s| !s.is_empty()) {
        return PathBuf::from(dir).join("settings.json");
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("meme-desk")
        .join("settings.json")
}

pub fn engine_cache_bin_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("MEME_DESK_CACHE_DIR").filter(|s| !s.is_empty()) {
        return PathBuf::from(dir).join("bin");
    }
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("meme-desk")
        .join("bin")
}

pub fn load_settings(path: &Path) -> Settings {
    match std::fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => Settings::default(),
    }
}

pub fn save_settings(path: &Path, settings: &Settings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| format!("serialize: {e}"))?;
    std::fs::write(path, json).map_err(|e| format!("write settings: {e}"))
}

/// Resolves the `meme` executable in priority order:
/// 1) Explicit setting / `MEME_BIN` env
/// 2) Sibling to `meme-desk` executable (and `<exe_dir>/bin/meme(.exe)`)
/// 3) `~/.cache/meme-desk/bin/meme(.exe)`
/// 4) `PATH`
pub fn resolve_meme_binary(settings: &Settings) -> Option<PathBuf> {
    let bin_name = if cfg!(windows) { "meme.exe" } else { "meme" };

    if let Some(custom) = &settings.custom_meme_bin {
        let p = PathBuf::from(custom);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(env_bin) = std::env::var("MEME_BIN") {
        let p = PathBuf::from(env_bin);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let sibling = dir.join(bin_name);
        if sibling.is_file() {
            return Some(sibling);
        }
        let sub = dir.join("bin").join(bin_name);
        if sub.is_file() {
            return Some(sub);
        }
    }
    let cached = engine_cache_bin_dir().join(bin_name);
    if cached.is_file() {
        return Some(cached);
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for entry in std::env::split_paths(&path_var) {
            let candidate = entry.join(bin_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn release_asset_info() -> Option<(&'static str, String)> {
    let (target, ext) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => ("x86_64-pc-windows-msvc", "zip"),
        ("macos", "aarch64") => ("aarch64-apple-darwin", "tar.gz"),
        ("linux", "x86_64") => ("x86_64-unknown-linux-gnu", "tar.gz"),
        ("linux", "aarch64") => ("aarch64-unknown-linux-gnu", "tar.gz"),
        _ => return None,
    };
    let filename = format!("meme-{OFFICIAL_VERSION}-{target}.{ext}");
    let url = format!(
        "https://github.com/qntx/meme/releases/download/v{OFFICIAL_VERSION}/{filename}"
    );
    Some((ext, url))
}

pub async fn download_official_engine(
    http: &reqwest::Client,
    mirror_prefix: Option<&str>,
) -> Result<PathBuf, String> {
    let (ext, raw_url) = release_asset_info()
        .ok_or_else(|| "Unsupported OS/ARCH for prebuilt meme binary".to_owned())?;
    let url = match mirror_prefix.map(str::trim).filter(|s| !s.is_empty()) {
        Some(prefix) => format!("{}/{}", prefix.trim_end_matches('/'), raw_url),
        None => raw_url,
    };

    let resp = http
        .get(&url)
        .header("User-Agent", "MemeDesk/0.1")
        .send()
        .await
        .map_err(|e| format!("Download request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Download failed with HTTP {}", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Read download body failed: {e}"))?;

    let dest_dir = engine_cache_bin_dir();
    std::fs::create_dir_all(&dest_dir).map_err(|e| format!("create bin dir: {e}"))?;

    if ext == "zip" {
        let reader = std::io::Cursor::new(bytes);
        let mut archive = zip::ZipArchive::new(reader).map_err(|e| format!("Invalid zip: {e}"))?;
        let mut found = None;
        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| format!("zip entry: {e}"))?;
            let name = file.name().to_owned();
            if name.ends_with("meme.exe") || name == "meme" {
                let out_name = Path::new(&name)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("meme.exe");
                let out_path = dest_dir.join(out_name);
                let mut out_file = std::fs::File::create(&out_path)
                    .map_err(|e| format!("create binary: {e}"))?;
                std::io::copy(&mut file, &mut out_file)
                    .map_err(|e| format!("write binary: {e}"))?;
                found = Some(out_path);
            }
        }
        found.ok_or_else(|| "Archive did not contain meme.exe".to_owned())
    } else {
        let tar_path = dest_dir.join("meme_release.tar.gz");
        std::fs::write(&tar_path, &bytes).map_err(|e| format!("write tar.gz: {e}"))?;
        let status = std::process::Command::new("tar")
            .args(["-xzf"])
            .arg(&tar_path)
            .arg("-C")
            .arg(&dest_dir)
            .status()
            .map_err(|e| format!("tar extract failed: {e}"))?;
        let _ = std::fs::remove_file(&tar_path);
        if !status.success() {
            return Err("tar extraction returned non-zero status".to_owned());
        }
        let bin = dest_dir.join("meme");
        if bin.is_file() {
            Ok(bin)
        } else {
            Err("Extracted archive missing meme binary".to_owned())
        }
    }
}

pub fn build_command(bin: &Path, settings: &Settings, args: &[&str]) -> Command {
    let mut cmd = Command::new(bin);
    if let Some(idx) = &settings.index_name
        && !idx.trim().is_empty()
    {
        cmd.arg("--index").arg(idx.trim());
    }
    cmd.args(args);
    cmd.env("NO_COLOR", "1");
    if settings.use_hf_mirror && std::env::var_os("HF_ENDPOINT").is_none() {
        cmd.env("HF_ENDPOINT", DEFAULT_HF_MIRROR);
    }
    if settings.force_cpu {
        cmd.env("MEME_FORCE_CPU", "1");
    }
    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW prevents flashing console windows on GUI calls
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

pub async fn run_capture(
    bin: &Path,
    settings: &Settings,
    args: &[&str],
) -> Result<(i32, String, String), String> {
    let output = build_command(bin, settings, args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| format!("Failed to spawn meme: {e}"))?;
    let code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    Ok((code, stdout, stderr))
}

pub async fn start_streaming_task(
    state: Arc<AppState>,
    kind: String,
    args: Vec<String>,
) -> Result<u64, String> {
    let (bin, settings) = {
        let s = state.settings.lock().await.clone();
        let b = resolve_meme_binary(&s)
            .ok_or_else(|| "meme binary not found. Please install or download it first.".to_owned())?;
        (b, s)
    };

    let job_id = {
        let mut t = state.task.lock().await;
        if t.running {
            return Err(format!("Task '{}' is already running", t.kind));
        }
        t.running = true;
        t.job_id += 1;
        t.kind.clone_from(&kind);
        t.logs.clear();
        t.last_status = "running".to_owned();
        t.job_id
    };

    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut child = build_command(&bin, &settings, &arg_refs)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start task: {e}"))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let state_bg = Arc::clone(&state);

    tokio::spawn(async move {
        let push_line = |st: Arc<AppState>, k: String, jid: u64, line: String| async move {
            {
                let mut t = st.task.lock().await;
                if t.logs.len() >= MAX_TASK_LOGS {
                    t.logs.pop_front();
                }
                t.logs.push_back(line.clone());
            }
            let _ = st.task_tx.send(TaskEvent {
                job_id: jid,
                kind: k,
                status: "running".to_owned(),
                line,
            });
        };

        let s1 = Arc::clone(&state_bg);
        let k1 = kind.clone();
        let h_out = tokio::spawn(async move {
            if let Some(out) = stdout {
                let mut lines = BufReader::new(out).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    push_line(Arc::clone(&s1), k1.clone(), job_id, line).await;
                }
            }
        });

        let s2 = Arc::clone(&state_bg);
        let k2 = kind.clone();
        let h_err = tokio::spawn(async move {
            if let Some(err) = stderr {
                let mut lines = BufReader::new(err).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    push_line(Arc::clone(&s2), k2.clone(), job_id, line).await;
                }
            }
        });

        let status = child.wait().await;
        let _ = h_out.await;
        let _ = h_err.await;

        let ok = matches!(status, Ok(s) if s.success());
        let final_status = if ok { "done" } else { "error" };
        let summary_line = match status {
            Ok(s) => format!("[{kind}] finished with exit code {}", s.code().unwrap_or(-1)),
            Err(e) => format!("[{kind}] wait failed: {e}"),
        };

        {
            let mut t = state_bg.task.lock().await;
            if t.logs.len() >= MAX_TASK_LOGS {
                t.logs.pop_front();
            }
            t.logs.push_back(summary_line.clone());
            t.running = false;
            t.last_status = final_status.to_owned();
        }
        if ok && kind == "pull" {
            let mut s = state_bg.settings.lock().await;
            s.milestones.pulled_models = true;
            let _ = save_settings(&state_bg.settings_path, &s);
        }
        let _ = state_bg.task_tx.send(TaskEvent {
            job_id,
            kind,
            status: final_status.to_owned(),
            line: summary_line,
        });
    });

    Ok(job_id)
}

pub async fn start_mcp_http(state: &Arc<AppState>) -> Result<u16, String> {
    let (bin, settings) = {
        let s = state.settings.lock().await.clone();
        let b = resolve_meme_binary(&s)
            .ok_or_else(|| "meme binary not found".to_owned())?;
        (b, s)
    };
    let port = settings.mcp_port;
    let port_str = port.to_string();

    {
        let mut mcp = state.mcp.lock().await;
        if let Some(child) = mcp.child.as_mut()
            && child.try_wait().ok().flatten().is_none()
        {
            return Ok(mcp.port);
        }
        let mut cmd = build_command(
            &bin,
            &settings,
            &["mcp", "--http", "--port", &port_str, "--host", "127.0.0.1"],
        );
        cmd.stdout(Stdio::null()).stderr(Stdio::null());
        let child = cmd.spawn().map_err(|e| format!("Failed to start MCP HTTP server: {e}"))?;
        mcp.child = Some(child);
        mcp.port = port;
        mcp.started_at = Some(Instant::now());
    }

    // Briefly poll /health up to 3s so the caller knows it's ready
    let health_url = format!("http://127.0.0.1:{port}/health");
    for _ in 0..15 {
        if state.http.get(&health_url).send().await.is_ok_and(|r| r.status().is_success()) {
            return Ok(port);
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    Ok(port)
}

pub async fn stop_mcp_http(state: &AppState) -> Result<bool, String> {
    let mut mcp = state.mcp.lock().await;
    if let Some(mut child) = mcp.child.take() {
        let _ = child.kill().await;
        let _ = child.wait().await;
        mcp.started_at = None;
        return Ok(true);
    }
    Ok(false)
}

pub async fn check_mcp_health(state: &AppState) -> (bool, u16, Option<u64>) {
    let (managed_alive, port) = {
        let mut mcp = state.mcp.lock().await;
        let alive = mcp
            .child
            .as_mut()
            .is_some_and(|c| c.try_wait().ok().flatten().is_none());
        if !alive {
            mcp.child = None;
            mcp.started_at = None;
        }
        let s = state.settings.lock().await;
        (alive, s.mcp_port)
    };

    let url = format!("http://127.0.0.1:{port}/health");
    if let Ok(resp) = state.http.get(&url).send().await
        && resp.status().is_success()
        && let Ok(val) = resp.json::<serde_json::Value>().await
    {
        let uptime = val.get("uptime").and_then(serde_json::Value::as_u64);
        return (true, port, uptime);
    }
    (managed_alive, port, None)
}

// ---------------------------------------------------------------------------
// Pure CLI output parsers (unit tested)
// ---------------------------------------------------------------------------

pub fn parse_collections(stdout: &str) -> Vec<CollectionInfo> {
    let mut items = Vec::new();
    let mut current: Option<CollectionInfo> = None;

    for raw_line in stdout.lines() {
        let line = raw_line.trim_end();
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Collections (") || trimmed.starts_with("No collections") {
            continue;
        }
        if !line.starts_with(' ') && trimmed.contains(" (meme://") && trimmed.ends_with(')') {
            if let Some(prev) = current.take() {
                items.push(prev);
            }
            if let Some((name, uri_part)) = trimmed.split_once(" (") {
                let uri = uri_part.trim_end_matches(')').to_owned();
                current = Some(CollectionInfo {
                    name: name.trim().to_owned(),
                    uri,
                    pattern: String::new(),
                    files: String::new(),
                    updated: String::new(),
                });
            }
        } else if let Some(col) = current.as_mut() {
            if let Some(rest) = trimmed.strip_prefix("Pattern:") {
                col.pattern = rest.trim().to_owned();
            } else if let Some(rest) = trimmed.strip_prefix("Files:") {
                col.files = rest.trim().to_owned();
            } else if let Some(rest) = trimmed.strip_prefix("Updated:") {
                col.updated = rest.trim().to_owned();
            }
        }
    }
    if let Some(last) = current {
        items.push(last);
    }
    items
}

pub fn parse_status(stdout: &str) -> StatusSummary {
    let mut summary = StatusSummary {
        raw: stdout.to_owned(),
        ..StatusSummary::default()
    };
    for raw_line in stdout.lines() {
        let t = raw_line.trim();
        if let Some(v) = t.strip_prefix("Index:") {
            summary.index_path = v.trim().to_owned();
        } else if let Some(v) = t.strip_prefix("Size:") {
            summary.size = v.trim().to_owned();
        } else if let Some(v) = t.strip_prefix("Total:") {
            summary.total_files = extract_first_usize(v);
        } else if let Some(v) = t.strip_prefix("Vectors:") {
            summary.vectors_embedded = extract_first_usize(v);
        } else if let Some(v) = t.strip_prefix("Pending:") {
            summary.pending_vectors = extract_first_usize(v);
        } else if let Some(v) = t.strip_prefix("Updated:") && summary.updated_ago.is_empty() {
            summary.updated_ago = v.trim().to_owned();
        } else if let Some(v) = t.strip_prefix("Status:") {
            summary.ast_status = v.trim().to_owned();
        } else if let Some(v) = t.strip_prefix("Languages:") {
            summary.ast_languages = v.trim().to_owned();
        }
    }
    summary
}

fn extract_first_usize(text: &str) -> usize {
    text.split_whitespace()
        .find_map(|tok| tok.replace(',', "").parse::<usize>().ok())
        .unwrap_or(0)
}

pub fn parse_search_json(stdout: &str) -> Result<Vec<SearchHit>, String> {
    let trimmed = stdout.trim();
    if trimmed.is_empty() || trimmed.starts_with("No results found") {
        return Ok(Vec::new());
    }
    let val: serde_json::Value =
        serde_json::from_str(trimmed).map_err(|e| format!("Invalid meme JSON output: {e}"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| "Expected JSON array from meme".to_owned())?;
    let mut hits = Vec::with_capacity(arr.len());
    for row in arr {
        let docid = row.get("docid").and_then(|v| v.as_str()).unwrap_or("").to_owned();
        let score = row.get("score").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let file = row.get("file").and_then(|v| v.as_str()).unwrap_or("").to_owned();
        let line = row
            .get("line")
            .and_then(|v| v.as_u64())
            .and_then(|n| usize::try_from(n).ok());
        let title = row.get("title").and_then(|v| v.as_str()).unwrap_or("").to_owned();
        let snippet = row
            .get("snippet")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        hits.push(SearchHit {
            docid,
            score,
            file,
            line,
            title,
            snippet,
        });
    }
    Ok(hits)
}

pub fn parse_get_doc(file_req: &str, stdout: &str) -> DocContent {
    let mut lines = stdout.lines();
    let mut docid = String::new();
    let mut body_lines = Vec::new();
    let mut saw_sep = false;

    if let Some(first) = lines.next() {
        if let Some((_, id)) = first.split_once("  #") {
            docid = format!("#{}", id.trim());
        } else if !first.trim().is_empty() {
            body_lines.push(first.to_owned());
        }
    }

    for line in lines {
        if !saw_sep && line.trim() == "---" {
            saw_sep = true;
            continue;
        }
        if saw_sep && body_lines.is_empty() && line.trim().is_empty() {
            continue;
        }
        let cleaned = strip_line_number_prefix(line);
        body_lines.push(cleaned);
    }

    let line_count = body_lines.len();
    DocContent {
        file: file_req.to_owned(),
        docid,
        body: body_lines.join("\n"),
        line_count,
    }
}

fn strip_line_number_prefix(line: &str) -> String {
    if let Some((num_part, rest)) = line.split_once(": ")
        && !num_part.is_empty()
        && num_part.chars().all(|c| c.is_ascii_digit())
    {
        return rest.to_owned();
    }
    line.to_owned()
}

pub fn parse_doctor(stdout: &str) -> DoctorReport {
    let mut checks = Vec::new();
    let mut next_steps = Vec::new();
    let mut in_steps = false;

    for raw_line in stdout.lines() {
        let t = raw_line.trim();
        if t.is_empty() {
            continue;
        }
        if t == "Recommended next steps" {
            in_steps = true;
            continue;
        }
        if in_steps {
            if let Some(step) = t.strip_prefix("- ") {
                next_steps.push(step.to_owned());
            }
            continue;
        }
        let parsed = [('✓', "ok"), ('⚠', "warn"), ('✗', "fail")]
            .into_iter()
            .find_map(|(ch, level)| t.strip_prefix(ch).map(|rest| (level, rest.trim())));
        if let Some((level, content)) = parsed {
            let (label, detail) = content
                .split_once(':')
                .map_or((content, ""), |(k, v)| (k.trim(), v.trim()));
            checks.push(DoctorCheck {
                level: level.to_owned(),
                label: label.to_owned(),
                detail: detail.to_owned(),
            });
        }
    }

    DoctorReport {
        checks,
        next_steps,
        raw: stdout.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_collection_list() {
        let sample = "Collections (2):\n\nnotes (meme://notes/)\n  Pattern:  **/*.md\n  Files:    42\n  Updated:  5m ago\n\ndocs (meme://docs/)\n  Pattern:  **/*.mdx\n  Files:    12\n  Updated:  1h ago\n";
        let cols = parse_collections(sample);
        assert_eq!(cols.len(), 2);
        assert_eq!(cols[0].name, "notes");
        assert_eq!(cols[0].files, "42");
        assert_eq!(cols[1].pattern, "**/*.mdx");
    }

    #[test]
    fn parses_status_summary() {
        let sample = "MEME Status\n\nIndex: C:\\demo\\index.sqlite\nSize:  124.0 KB\n\nDocuments\n  Total:    12 files indexed\n  Vectors:  8 embedded\n  Pending:  4 need embedding (run 'meme embed')\n  Updated:  2m ago\n\nAST Chunking\n  Status:   active\n  Languages: rust, typescript\n";
        let st = parse_status(sample);
        assert_eq!(st.total_files, 12);
        assert_eq!(st.vectors_embedded, 8);
        assert_eq!(st.pending_vectors, 4);
        assert_eq!(st.ast_status, "active");
    }

    #[test]
    fn parses_search_hits_and_empty() {
        assert!(parse_search_json("No results found.").unwrap().is_empty());
        let sample = r##"[{"docid":"#79ee0b","score":0.85,"file":"meme://notes/hello.md","line":3,"title":"hello","snippet":"world"}]"##;
        let hits = parse_search_json(sample).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].docid, "#79ee0b");
        assert_eq!(hits[0].line, Some(3));
    }

    #[test]
    fn parses_doc_body_without_line_numbers() {
        let sample = "meme://notes/hello.md  #79ee0b\n---\n\n1: # Hello\n2: World\n";
        let doc = parse_get_doc("meme://notes/hello.md", sample);
        assert_eq!(doc.docid, "#79ee0b");
        assert_eq!(doc.body, "# Hello\nWorld");
        assert_eq!(doc.line_count, 2);
    }

    #[test]
    fn parses_doctor_report() {
        let sample = "MEME Doctor\n✓ SQLite runtime: 3.54.1\n⚠ model cache: missing 3/3\nRecommended next steps\n  - Run `meme pull`\n";
        let rep = parse_doctor(sample);
        assert_eq!(rep.checks.len(), 2);
        assert_eq!(rep.checks[0].level, "ok");
        assert_eq!(rep.checks[1].level, "warn");
        assert_eq!(rep.next_steps, vec!["Run `meme pull`"]);
    }
}
