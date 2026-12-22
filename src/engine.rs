//! Core process orchestration, settings storage, official `meme` binary
//! discovery/download, and pure output parsers.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::BufReader;
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, broadcast};

const OFFICIAL_VERSION: &str = "1.0.0";
const DEFAULT_HF_MIRROR: &str = "https://hf-mirror.com";
const MAX_TASK_LOGS: usize = 300;
const MAX_TASK_LOG_LINE_BYTES: usize = 16 * 1024;
const MAX_CAPTURE_BYTES: usize = 16 * 1024 * 1024;
const MAX_ENGINE_DOWNLOAD_BYTES: usize = 128 * 1024 * 1024;
const MAX_ENGINE_BINARY_BYTES: usize = 64 * 1024 * 1024;
const MAX_MCP_STDERR_BYTES: usize = 4 * 1024;
const MAX_DOWNLOAD_REDIRECTS: usize = 10;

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
pub struct IndexStoragePaths {
    pub index_name: String,
    pub db_path: String,
    pub config_path: String,
    pub models_dir: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResetIndexResult {
    pub index_name: String,
    pub removed_files: Vec<String>,
    pub config_path: String,
    pub models_dir: String,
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
    pub stderr_buf: Option<Arc<std::sync::Mutex<String>>>,
}

impl Default for McpDaemon {
    fn default() -> Self {
        Self {
            child: None,
            port: 8181,
            stderr_buf: None,
        }
    }
}

pub struct McpHealth {
    pub running: bool,
    pub managed: bool,
    pub port: u16,
    pub uptime: Option<u64>,
}

#[derive(Debug)]
pub enum TaskStartError {
    MissingBinary(String),
    Conflict(String),
    Spawn(String),
}

impl std::fmt::Display for TaskStartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingBinary(msg) | Self::Conflict(msg) | Self::Spawn(msg) => f.write_str(msg),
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
    pub index_write: Arc<Mutex<()>>,
}

impl AppState {
    pub fn new(cli_index: Option<String>, cli_bin: Option<String>) -> Arc<Self> {
        Self::with_settings_path(default_settings_path(), cli_index, cli_bin)
    }

    pub(crate) fn with_settings_path(
        settings_path: PathBuf,
        cli_index: Option<String>,
        cli_bin: Option<String>,
    ) -> Arc<Self> {
        let mut settings = load_settings(&settings_path);
        if settings
            .index_name
            .as_deref()
            .is_some_and(|name| !is_valid_index_name(name))
        {
            settings.index_name = None;
        }
        if settings.mcp_port < 1024 {
            settings.mcp_port = Settings::default().mcp_port;
        }
        if let Some(index) = cli_index {
            settings.index_name = Some(index);
        }
        if let Some(bin) = cli_bin {
            settings.custom_meme_bin = Some(bin);
        }
        let (task_tx, _) = broadcast::channel(128);
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                let previous = attempt.previous().last();
                if attempt.previous().len() >= MAX_DOWNLOAD_REDIRECTS
                    || previous.is_some_and(|url| {
                        url.scheme() == "https" && attempt.url().scheme() != "https"
                    })
                {
                    attempt.stop()
                } else {
                    attempt.follow()
                }
            }))
            .build()
            .expect("valid reqwest client configuration");
        Arc::new(Self {
            settings: Mutex::new(settings),
            settings_path,
            mcp: Mutex::new(McpDaemon::default()),
            task: Mutex::new(TaskState::default()),
            task_tx,
            http,
            index_write: Arc::new(Mutex::new(())),
        })
    }
}

pub fn is_valid_index_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 64
        && bytes[0].is_ascii_alphanumeric()
        && !name.contains("..")
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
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

fn meme_home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var_os("USERPROFILE").filter(|s| !s.is_empty()))
        .map(PathBuf::from)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn meme_cache_dir() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|s| !s.is_empty()) {
        return PathBuf::from(xdg).join("meme");
    }
    meme_home_dir().join(".cache").join("meme")
}

fn meme_config_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("MEME_CONFIG_DIR").filter(|s| !s.is_empty()) {
        return PathBuf::from(dir);
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|s| !s.is_empty()) {
        return PathBuf::from(xdg).join("meme");
    }
    meme_home_dir().join(".config").join("meme")
}

pub fn resolve_active_index_paths(settings: &Settings) -> IndexStoragePaths {
    let index_name = settings
        .index_name
        .as_deref()
        .filter(|name| is_valid_index_name(name))
        .unwrap_or("index")
        .to_owned();

    let db_path = std::env::var_os("INDEX_PATH")
        .filter(|s| !s.is_empty())
        .map_or_else(
            || meme_cache_dir().join(format!("{index_name}.sqlite")),
            PathBuf::from,
        );
    let config_path = meme_config_dir().join(format!("{index_name}.yml"));
    let models_dir = meme_cache_dir().join("models");

    IndexStoragePaths {
        index_name,
        db_path: db_path.display().to_string(),
        config_path: config_path.display().to_string(),
        models_dir: models_dir.display().to_string(),
    }
}

pub fn load_settings(path: &Path) -> Settings {
    match std::fs::read_to_string(path) {
        Ok(raw) => {
            let mut settings = serde_json::from_str::<Settings>(&raw).unwrap_or_default();
            if settings
                .index_name
                .as_deref()
                .is_some_and(|name| !is_valid_index_name(name))
            {
                settings.index_name = None;
            }
            if settings.mcp_port < 1024 {
                settings.mcp_port = Settings::default().mcp_port;
            }
            settings
        }
        Err(_) => Settings::default(),
    }
}

pub fn save_settings(path: &Path, settings: &Settings) -> Result<(), String> {
    if settings
        .index_name
        .as_deref()
        .is_some_and(|name| !is_valid_index_name(name))
    {
        return Err("Invalid index name".to_owned());
    }
    if settings.mcp_port < 1024 {
        return Err("MCP port must be between 1024 and 65535".to_owned());
    }
    if let Some(custom) = settings
        .custom_meme_bin
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        && (custom.chars().any(char::is_control) || !Path::new(custom).is_file())
    {
        return Err("Custom meme executable path does not point to a file".to_owned());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| format!("serialize: {e}"))?;
    atomic_write(path, json.as_bytes()).map_err(|e| format!("write settings: {e}"))
}

pub(crate) fn atomic_write(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    let filename = path
        .file_name()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing filename"))?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp_path = path.with_file_name(format!(
        ".{}.{}.{}.tmp",
        filename.to_string_lossy(),
        std::process::id(),
        nonce
    ));
    let write_result = (|| {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        file.write_all(contents)?;
        file.sync_all()?;
        replace_file(&temp_path, path)
    })();
    if write_result.is_err() {
        let _ = std::fs::remove_file(&temp_path);
    }
    write_result
}

#[cfg(not(windows))]
fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(from, to)
}

#[cfg(windows)]
fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };

    let from: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
    let to: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: both paths are valid, nul-terminated UTF-16 strings kept alive for this call.
    let result = unsafe {
        MoveFileExW(
            from.as_ptr(),
            to.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if result == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Resolves the `meme` executable in priority order:
/// 1) Explicit setting / `MEME_BIN` env
/// 2) Sibling to `meme-desk` executable (and `<exe_dir>/bin/meme(.exe)`)
/// 3) `~/.cache/meme-desk/bin/meme(.exe)`
/// 4) `PATH`
pub fn resolve_meme_binary(settings: &Settings) -> Option<PathBuf> {
    let bin_name = if cfg!(windows) { "meme.exe" } else { "meme" };

    if let Some(custom) = settings
        .custom_meme_bin
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
    {
        let path = PathBuf::from(custom);
        return path.is_file().then_some(path);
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

pub fn release_asset_info() -> Option<(&'static str, String, &'static str)> {
    let (target, ext, sha256) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => (
            "x86_64-pc-windows-msvc",
            "zip",
            "2cb7fb15399732e6d2bc8c1526c2974d440534f8c8c79f4493fea4b7d937406d",
        ),
        ("macos", "aarch64") => (
            "aarch64-apple-darwin",
            "tar.gz",
            "800a3e98f9e3970087fa0fba567efad78ace4d46e552562239b6750d23a35fba",
        ),
        ("linux", "x86_64") => (
            "x86_64-unknown-linux-gnu",
            "tar.gz",
            "dd77c09d781d9256ac3016b244aba0677fbb975f27c9b58d4d485c9e22e23ca6",
        ),
        ("linux", "aarch64") => (
            "aarch64-unknown-linux-gnu",
            "tar.gz",
            "c6a2b565ed1b4bb989a271797c051fd8e1cd16cbd1d2010fe076ab87becfd31a",
        ),
        _ => return None,
    };
    let filename = format!("meme-{OFFICIAL_VERSION}-{target}.{ext}");
    let url =
        format!("https://github.com/qntx/meme/releases/download/v{OFFICIAL_VERSION}/{filename}");
    Some((ext, url, sha256))
}

pub async fn download_official_engine(
    http: &reqwest::Client,
    mirror_prefix: Option<&str>,
) -> Result<PathBuf, String> {
    let (ext, raw_url, expected_sha256) = release_asset_info()
        .ok_or_else(|| "Unsupported OS/ARCH for prebuilt meme binary".to_owned())?;
    let url = match mirror_prefix.map(str::trim).filter(|s| !s.is_empty()) {
        Some(prefix) => {
            let parsed = reqwest::Url::parse(prefix)
                .map_err(|_| "Mirror prefix must be a valid HTTPS URL".to_owned())?;
            if parsed.scheme() != "https"
                || parsed.host_str().is_none()
                || !parsed.username().is_empty()
                || parsed.password().is_some()
                || parsed.query().is_some()
                || parsed.fragment().is_some()
            {
                return Err(
                    "Mirror prefix must be a valid HTTPS URL without credentials or query"
                        .to_owned(),
                );
            }
            format!("{}/{}", prefix.trim_end_matches('/'), raw_url)
        }
        None => raw_url,
    };

    let resp = http
        .get(&url)
        .header("User-Agent", "MemeDesk/0.1")
        .send()
        .await
        .map_err(|e| format!("Download request failed: {e}"))?;
    if resp.url().scheme() != "https" {
        return Err("Engine download was redirected away from HTTPS".to_owned());
    }
    if !resp.status().is_success() {
        return Err(format!("Download failed with HTTP {}", resp.status()));
    }
    if resp
        .content_length()
        .is_some_and(|length| length > MAX_ENGINE_DOWNLOAD_BYTES as u64)
    {
        return Err("Engine download exceeds the 128 MiB size limit".to_owned());
    }
    let mut response = resp;
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| format!("Read download body failed: {e}"))?
    {
        if bytes.len().saturating_add(chunk.len()) > MAX_ENGINE_DOWNLOAD_BYTES {
            return Err("Engine download exceeds the 128 MiB size limit".to_owned());
        }
        bytes.extend_from_slice(&chunk);
    }

    let digest = Sha256::digest(&bytes);
    let mut actual_sha256 = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(actual_sha256, "{byte:02x}");
    }
    if actual_sha256 != expected_sha256 {
        return Err(format!(
            "Engine archive SHA-256 mismatch (expected {expected_sha256}, got {actual_sha256})"
        ));
    }

    let dest_dir = engine_cache_bin_dir();
    tokio::task::spawn_blocking(move || extract_verified_engine_archive(ext, bytes, dest_dir))
        .await
        .map_err(|e| format!("Engine extraction task failed: {e}"))?
}

fn extract_verified_engine_archive(
    ext: &'static str,
    bytes: Vec<u8>,
    dest_dir: PathBuf,
) -> Result<PathBuf, String> {
    use std::io::Read;

    std::fs::create_dir_all(&dest_dir).map_err(|e| format!("create bin dir: {e}"))?;

    if ext == "zip" {
        let reader = std::io::Cursor::new(bytes);
        let mut archive = zip::ZipArchive::new(reader).map_err(|e| format!("Invalid zip: {e}"))?;
        if archive.len() > 10_000 {
            return Err("Engine archive contains too many entries".to_owned());
        }
        let mut found = None;
        for i in 0..archive.len() {
            let file = archive.by_index(i).map_err(|e| format!("zip entry: {e}"))?;
            let name = file.name().to_owned();
            let is_binary = Path::new(&name)
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case("meme.exe"));
            if is_binary && !file.is_dir() && found.is_none() {
                if file.size() > MAX_ENGINE_BINARY_BYTES as u64 {
                    return Err("Engine binary exceeds the 64 MiB size limit".to_owned());
                }
                let out_path = dest_dir.join("meme.exe");
                let mut binary = Vec::with_capacity(file.size() as usize);
                let mut limited = file.take((MAX_ENGINE_BINARY_BYTES + 1) as u64);
                limited
                    .read_to_end(&mut binary)
                    .map_err(|e| format!("read binary from zip: {e}"))?;
                if binary.len() > MAX_ENGINE_BINARY_BYTES {
                    return Err("Engine binary exceeds the 64 MiB size limit".to_owned());
                }
                if binary.is_empty() {
                    return Err("Extracted meme binary is empty".to_owned());
                }
                atomic_write(&out_path, &binary).map_err(|e| format!("write binary: {e}"))?;
                found = Some(out_path);
            }
        }
        found.ok_or_else(|| "Archive did not contain meme.exe".to_owned())
    } else {
        let tar_path = dest_dir.join(format!(
            "meme_release_{}_{}.tar.gz",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::write(&tar_path, &bytes).map_err(|e| format!("write tar.gz: {e}"))?;
        let extraction = (|| {
            let listing = std::process::Command::new("tar")
                .args(["-tzf"])
                .arg(&tar_path)
                .output()
                .map_err(|e| format!("tar listing failed: {e}"))?;
            if !listing.status.success() {
                return Err("Could not list engine archive".to_owned());
            }
            let listing_text = String::from_utf8_lossy(&listing.stdout);
            let entry = listing_text
                .lines()
                .map(str::trim)
                .find(|name| {
                    Path::new(name).file_name().and_then(|file| file.to_str()) == Some("meme")
                })
                .ok_or_else(|| "Archive did not contain meme binary".to_owned())?;
            let mut child = std::process::Command::new("tar")
                .args(["-xOzf"])
                .arg(&tar_path)
                .arg("--")
                .arg(entry)
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("tar extraction failed: {e}"))?;
            let Some(stdout) = child.stdout.take() else {
                return Err("tar extraction did not provide output".to_owned());
            };
            let mut binary = Vec::new();
            let mut limited = stdout.take((MAX_ENGINE_BINARY_BYTES + 1) as u64);
            limited
                .read_to_end(&mut binary)
                .map_err(|e| format!("read extracted binary: {e}"))?;
            if binary.len() > MAX_ENGINE_BINARY_BYTES {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Engine binary exceeds the 64 MiB size limit".to_owned());
            }
            let status = child
                .wait()
                .map_err(|e| format!("wait for tar extraction: {e}"))?;
            if !status.success() {
                return Err("Archive did not contain a readable meme binary".to_owned());
            }
            if binary.is_empty() {
                return Err("Extracted meme binary is empty".to_owned());
            }
            Ok(binary)
        })();
        let _ = std::fs::remove_file(&tar_path);
        let binary = extraction?;
        let bin = dest_dir.join("meme");
        atomic_write(&bin, &binary).map_err(|e| format!("write binary: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("set executable permission: {e}"))?;
        }
        Ok(bin)
    }
}

pub fn build_command(bin: &Path, settings: &Settings, args: &[&str]) -> Command {
    let mut cmd = Command::new(bin);
    if let Some(idx) = settings
        .index_name
        .as_deref()
        .filter(|name| is_valid_index_name(name))
    {
        cmd.arg("--index").arg(idx);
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
    let mut command = build_command(bin, settings, args);
    command.kill_on_drop(true);
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn meme: {e}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Missing meme stdout".to_owned())?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "Missing meme stderr".to_owned())?;
    let stdout_task = tokio::spawn(read_bounded(stdout, MAX_CAPTURE_BYTES));
    let stderr_task = tokio::spawn(read_bounded(stderr, MAX_CAPTURE_BYTES));
    let status = tokio::time::timeout(std::time::Duration::from_secs(300), child.wait())
        .await
        .map_err(|_| "Meme command timed out after 300 seconds".to_owned())?
        .map_err(|e| format!("Failed waiting for meme: {e}"))?;
    let (stdout, stdout_truncated) = stdout_task
        .await
        .map_err(|e| format!("Read meme stdout task failed: {e}"))?
        .map_err(|e| format!("Read meme stdout failed: {e}"))?;
    let (stderr, stderr_truncated) = stderr_task
        .await
        .map_err(|e| format!("Read meme stderr task failed: {e}"))?
        .map_err(|e| format!("Read meme stderr failed: {e}"))?;
    if stdout_truncated || stderr_truncated {
        return Err("Meme command output exceeded the 16 MiB limit".to_owned());
    }
    let code = status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&stdout).into_owned();
    let stderr = String::from_utf8_lossy(&stderr).into_owned();
    Ok((code, stdout, stderr))
}

async fn read_bounded<R>(mut reader: R, limit: usize) -> std::io::Result<(Vec<u8>, bool)>
where
    R: tokio::io::AsyncRead + Unpin,
{
    use tokio::io::AsyncReadExt;

    let mut output = Vec::with_capacity(limit.min(64 * 1024));
    let mut chunk = [0_u8; 8192];
    let mut truncated = false;
    loop {
        let count = reader.read(&mut chunk).await?;
        if count == 0 {
            break;
        }
        let remaining = limit.saturating_sub(output.len());
        let kept = count.min(remaining);
        output.extend_from_slice(&chunk[..kept]);
        truncated |= kept < count;
    }
    Ok((output, truncated))
}

async fn read_task_line<R>(reader: &mut R, skip_lf: &mut bool) -> std::io::Result<Option<String>>
where
    R: tokio::io::AsyncBufRead + Unpin,
{
    use tokio::io::AsyncBufReadExt;

    let mut bytes = Vec::with_capacity(512);
    let mut truncated = false;
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            if bytes.is_empty() {
                return Ok(None);
            }
            break;
        }
        if bytes.is_empty() && *skip_lf {
            *skip_lf = false;
            if available.first() == Some(&b'\n') {
                reader.consume(1);
                continue;
            }
        }
        let delimiter = available
            .iter()
            .position(|byte| matches!(*byte, b'\r' | b'\n'));
        let content_len = delimiter.unwrap_or(available.len());
        let is_cr = delimiter.is_some_and(|index| available[index] == b'\r');
        let adjacent_lf = is_cr && available.get(content_len + 1) == Some(&b'\n');
        let consumed = delimiter.map_or(available.len(), |index| {
            index + if adjacent_lf { 2 } else { 1 }
        });
        let remaining = MAX_TASK_LOG_LINE_BYTES.saturating_sub(bytes.len());
        let kept = content_len.min(remaining);
        bytes.extend_from_slice(&available[..kept]);
        truncated |= kept < content_len;
        reader.consume(consumed);
        if delimiter.is_some() {
            *skip_lf = is_cr && !adjacent_lf;
            break;
        }
    }

    if truncated {
        const MARKER: &[u8] = b" ... [line truncated]";
        bytes.truncate(MAX_TASK_LOG_LINE_BYTES - MARKER.len());
        bytes.extend_from_slice(MARKER);
    }
    let line = String::from_utf8_lossy(&bytes);
    Ok(Some(strip_ansi_controls(&line)))
}

fn strip_ansi_controls(line: &str) -> String {
    let mut output = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            match chars.next() {
                Some('[') => {
                    for code in chars.by_ref() {
                        if ('@'..='~').contains(&code) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    while let Some(code) = chars.next() {
                        if code == '\u{7}' {
                            break;
                        }
                        if code == '\u{1b}' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some('P' | '^' | '_') => {
                    while let Some(code) = chars.next() {
                        if code == '\u{1b}' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) | None => {}
            }
        } else if !ch.is_control() || ch == '\t' {
            output.push(ch);
        }
    }
    output
}

pub async fn start_streaming_task(
    state: Arc<AppState>,
    kind: String,
    args: Vec<String>,
) -> Result<u64, TaskStartError> {
    let write_guard =
        state.index_write.clone().try_lock_owned().map_err(|_| {
            TaskStartError::Conflict("Another index write is in progress".to_owned())
        })?;
    let (bin, settings) = {
        let s = state.settings.lock().await.clone();
        let b = resolve_meme_binary(&s).ok_or_else(|| {
            TaskStartError::MissingBinary(
                "meme binary not found. Please install or download it first.".to_owned(),
            )
        })?;
        (b, s)
    };

    let job_id = {
        let mut t = state.task.lock().await;
        if t.running {
            return Err(TaskStartError::Conflict(format!(
                "Task '{}' is already running",
                t.kind
            )));
        }
        t.running = true;
        t.job_id += 1;
        t.kind.clone_from(&kind);
        t.logs.clear();
        t.last_status = "running".to_owned();
        t.job_id
    };

    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut command = build_command(&bin, &settings, &arg_refs);
    command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            let message = format!("Failed to start task: {error}");
            {
                let mut task = state.task.lock().await;
                if task.job_id == job_id {
                    task.running = false;
                    task.last_status = "error".to_owned();
                    if task.logs.len() >= MAX_TASK_LOGS {
                        task.logs.pop_front();
                    }
                    task.logs.push_back(message.clone());
                }
            }
            let _ = state.task_tx.send(TaskEvent {
                job_id,
                kind,
                status: "error".to_owned(),
                line: message.clone(),
            });
            return Err(TaskStartError::Spawn(message));
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let state_bg = Arc::clone(&state);

    tokio::spawn(async move {
        let _write_guard = write_guard;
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
                let mut lines = BufReader::new(out);
                let mut skip_lf = false;
                while let Ok(Some(line)) = read_task_line(&mut lines, &mut skip_lf).await {
                    push_line(Arc::clone(&s1), k1.clone(), job_id, line).await;
                }
            }
        });

        let s2 = Arc::clone(&state_bg);
        let k2 = kind.clone();
        let h_err = tokio::spawn(async move {
            if let Some(err) = stderr {
                let mut lines = BufReader::new(err);
                let mut skip_lf = false;
                while let Ok(Some(line)) = read_task_line(&mut lines, &mut skip_lf).await {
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
            Ok(s) => format!(
                "[{kind}] finished with exit code {}",
                s.code().unwrap_or(-1)
            ),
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
    let settings = state.settings.lock().await.clone();
    let port = settings.mcp_port;
    {
        let mut mcp = state.mcp.lock().await;
        if let Some(child) = mcp.child.as_mut() {
            match child.try_wait() {
                Ok(None) => {
                    let running_port = mcp.port;
                    drop(mcp);
                    if mcp_health_at(state, running_port).await {
                        return Ok(running_port);
                    }
                    return Err(format!(
                        "Managed MCP server is running but unhealthy on port {running_port}"
                    ));
                }
                Ok(Some(_)) | Err(_) => {
                    mcp.child = None;
                    mcp.stderr_buf = None;
                }
            }
        }
    }

    if mcp_health_at(state, port).await {
        return Ok(port);
    }

    let Some(bin) = resolve_meme_binary(&settings) else {
        return Err("meme binary not found".to_owned());
    };
    let stderr_buf = Arc::new(std::sync::Mutex::new(String::new()));
    {
        let mut mcp = state.mcp.lock().await;
        let port_str = port.to_string();
        let mut cmd = build_command(
            &bin,
            &settings,
            &["mcp", "--http", "--port", &port_str, "--host", "127.0.0.1"],
        );
        cmd.stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start MCP HTTP server: {e}"))?;
        if let Some(stderr) = child.stderr.take() {
            let buf = Arc::clone(&stderr_buf);
            tokio::spawn(async move {
                if let Ok((bytes, _)) = read_bounded(stderr, MAX_MCP_STDERR_BYTES).await {
                    let cleaned = strip_ansi_controls(&String::from_utf8_lossy(&bytes))
                        .trim()
                        .to_owned();
                    if let Ok(mut guard) = buf.lock() {
                        *guard = cleaned;
                    }
                }
            });
        }
        mcp.child = Some(child);
        mcp.port = port;
        mcp.stderr_buf = Some(Arc::clone(&stderr_buf));
    }

    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let exited = {
            let mut mcp = state.mcp.lock().await;
            match mcp.child.as_mut().and_then(|child| child.try_wait().ok()) {
                Some(Some(_)) | None => {
                    mcp.child = None;
                    mcp.stderr_buf = None;
                    true
                }
                Some(None) => false,
            }
        };
        if exited {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            let detail = stderr_buf
                .lock()
                .ok()
                .map(|s| s.clone())
                .unwrap_or_default();
            return Err(if detail.is_empty() {
                format!("MCP HTTP server exited before becoming healthy on port {port}")
            } else {
                format!("MCP HTTP server exited on port {port}: {detail}")
            });
        }
        if mcp_health_at(state, port).await {
            return Ok(port);
        }
        if tokio::time::Instant::now() >= deadline {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let mut mcp = state.mcp.lock().await;
    if let Some(mut child) = mcp.child.take() {
        let _ = child.kill().await;
        let _ = child.wait().await;
    }
    mcp.stderr_buf = None;
    drop(mcp);
    let detail = stderr_buf
        .lock()
        .ok()
        .map(|s| s.clone())
        .unwrap_or_default();
    Err(if detail.is_empty() {
        format!("MCP HTTP server did not become healthy on port {port}")
    } else {
        format!("MCP HTTP server did not become healthy on port {port}: {detail}")
    })
}

async fn mcp_health_at(state: &AppState, port: u16) -> bool {
    let health_url = format!("http://127.0.0.1:{port}/health");
    tokio::time::timeout(
        std::time::Duration::from_millis(400),
        state.http.get(health_url).send(),
    )
    .await
    .is_ok_and(|response| response.is_ok_and(|response| response.status().is_success()))
}

pub async fn stop_mcp_http(state: &AppState) -> Result<bool, String> {
    let mut mcp = state.mcp.lock().await;
    mcp.stderr_buf = None;
    if let Some(mut child) = mcp.child.take() {
        if child
            .try_wait()
            .map_err(|e| format!("Failed to inspect MCP server: {e}"))?
            .is_none()
        {
            child
                .kill()
                .await
                .map_err(|e| format!("Failed to stop MCP server: {e}"))?;
            child
                .wait()
                .await
                .map_err(|e| format!("Failed to wait for MCP server: {e}"))?;
            return Ok(true);
        }
        return Ok(false);
    }
    Ok(false)
}

fn remove_index_db_files(db_path: &Path) -> Result<Vec<String>, String> {
    let db_str = db_path.display().to_string();
    let candidates = [
        db_path.to_path_buf(),
        PathBuf::from(format!("{db_str}-wal")),
        PathBuf::from(format!("{db_str}-shm")),
    ];

    let mut removed = Vec::new();
    for path in candidates {
        if path.is_file() {
            std::fs::remove_file(&path).map_err(|e| {
                format!(
                    "Failed to remove index file {} (another MemeDesk or external AI/MCP client may still hold the database): {e}",
                    path.display()
                )
            })?;
            removed.push(path.display().to_string());
        }
    }
    Ok(removed)
}

/// Clears only the active index SQLite database (`.sqlite`, `-wal`, `-shm`) so
/// documents and vectors are wiped while preserving registered collection paths
/// (`.yml`) and downloaded GGUF models (`models/`).
pub async fn reset_active_index(state: &Arc<AppState>) -> Result<ResetIndexResult, (u16, String)> {
    let _write_guard = state
        .index_write
        .clone()
        .try_lock_owned()
        .map_err(|_| (409, "Another index write is in progress".to_owned()))?;
    {
        let t = state.task.lock().await;
        if t.running {
            return Err((
                409,
                format!(
                    "Task '{}' is running; wait for it to finish before clearing the index",
                    t.kind
                ),
            ));
        }
    }

    if let Err(e) = stop_mcp_http(state).await {
        return Err((
            500,
            format!("Failed to stop MCP HTTP daemon before reset: {e}"),
        ));
    }

    let settings = state.settings.lock().await.clone();
    let paths = resolve_active_index_paths(&settings);
    let removed_files = remove_index_db_files(Path::new(&paths.db_path)).map_err(|e| (500, e))?;

    {
        let mut s = state.settings.lock().await;
        s.milestones.ran_search = false;
        let _ = save_settings(&state.settings_path, &s);
    }

    Ok(ResetIndexResult {
        index_name: paths.index_name,
        removed_files,
        config_path: paths.config_path,
        models_dir: paths.models_dir,
    })
}

pub async fn check_mcp_health(state: &AppState) -> McpHealth {
    let (managed_alive, managed_port) = {
        let mut mcp = state.mcp.lock().await;
        let alive = match mcp.child.as_mut() {
            Some(child) => match child.try_wait() {
                Ok(None) => true,
                Ok(Some(_)) | Err(_) => {
                    mcp.child = None;
                    mcp.stderr_buf = None;
                    false
                }
            },
            None => false,
        };
        (alive, mcp.port)
    };
    let configured_port = state.settings.lock().await.mcp_port;
    let port = if managed_alive {
        managed_port
    } else {
        configured_port
    };
    let url = format!("http://127.0.0.1:{port}/health");
    let response = tokio::time::timeout(
        std::time::Duration::from_millis(500),
        state.http.get(url).send(),
    )
    .await;
    if let Ok(Ok(resp)) = response
        && resp.status().is_success()
        && let Ok(Ok(val)) = tokio::time::timeout(
            std::time::Duration::from_millis(500),
            resp.json::<serde_json::Value>(),
        )
        .await
    {
        let uptime = val.get("uptime").and_then(serde_json::Value::as_u64);
        return McpHealth {
            running: true,
            managed: managed_alive,
            port,
            uptime,
        };
    }
    McpHealth {
        running: false,
        managed: managed_alive,
        port,
        uptime: None,
    }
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
        if trimmed.is_empty()
            || trimmed.starts_with("Collections (")
            || trimmed.starts_with("No collections")
        {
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
        } else if let Some(v) = t.strip_prefix("Updated:")
            && summary.updated_ago.is_empty()
        {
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
    let rows: Vec<&serde_json::Value> = match &val {
        serde_json::Value::Array(rows) => rows.iter().collect(),
        serde_json::Value::Object(object) => {
            if let Some(rows) = object.get("results").and_then(serde_json::Value::as_array) {
                rows.iter().collect()
            } else if object.contains_key("file") {
                vec![&val]
            } else {
                return Err("Expected a search hit or hit array from meme".to_owned());
            }
        }
        _ => return Err("Expected a search hit or hit array from meme".to_owned()),
    };
    let mut hits = Vec::with_capacity(rows.len());
    for row in rows {
        let docid = row
            .get("docid")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let score = row.get("score").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let file = row
            .get("file")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let line = row
            .get("line")
            .and_then(|v| v.as_u64())
            .filter(|line| *line > 0)
            .and_then(|n| usize::try_from(n).ok());
        let title = row
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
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
    let lines: Vec<&str> = stdout.lines().collect();
    let mut docid = String::new();
    if let Some(header) = lines.first()
        && let Some((_, id)) = header.split_once("  #")
    {
        docid = format!("#{}", id.trim());
    }

    // The first section is command metadata and must not shift source line numbers.
    let separator = lines.iter().position(|line| line.trim() == "---");
    let content_start = separator.map_or(0, |index| {
        let first_content = index + 1;
        if lines.get(first_content).is_some_and(|line| line.is_empty()) {
            first_content + 1
        } else {
            first_content
        }
    });
    let content = &lines[content_start..];
    let mut body_lines = Vec::with_capacity(content.len());
    for line in content {
        body_lines.push((*line).to_owned());
    }

    let line_count = body_lines.len();
    DocContent {
        file: file_req.to_owned(),
        docid,
        body: body_lines.join("\n"),
        line_count,
    }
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
        assert!(parse_search_json("[]").unwrap().is_empty());
        let row = r##"{"docid":"#79ee0b","score":0.85,"file":"meme://notes/hello.md","line":3,"title":"hello","snippet":"world"}"##;
        let array = format!("[{row}]");
        let wrapped = format!("{{\"results\":[{row}]}}");
        for sample in [row.to_owned(), array, wrapped] {
            let hits = parse_search_json(&sample).unwrap();
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].docid, "#79ee0b");
            assert_eq!(hits[0].line, Some(3));
        }
    }

    #[test]
    fn parses_doc_body_without_line_numbers() {
        let sample = "meme://notes/hello.md  #79ee0b\n---\n\n# Hello\nWorld\n";
        let doc = parse_get_doc("meme://notes/hello.md", sample);
        assert_eq!(doc.docid, "#79ee0b");
        assert_eq!(doc.body, "# Hello\nWorld");
        assert_eq!(doc.line_count, 2);
    }

    #[test]
    fn path_only_get_header_does_not_shift_source_lines() {
        let sample = "D:\\\\notes\\\\hello.md\n---\n\n# Hello\nWorld\n";
        let doc = parse_get_doc("D:\\\\notes\\\\hello.md", sample);
        assert_eq!(doc.body, "# Hello\nWorld");
        assert_eq!(doc.line_count, 2);
    }

    #[test]
    fn preserves_blank_first_source_line() {
        let doc = parse_get_doc("notes.md", "notes.md\n---\n\n\n# Heading\n");
        assert_eq!(doc.body, "\n# Heading");
        assert_eq!(doc.line_count, 2);
    }

    #[test]
    fn parses_single_search_object_and_results_wrapper() {
        let hit = r#"{"file":"D:/notes/one.md","line":7,"score":0.9}"#;
        assert_eq!(parse_search_json(hit).unwrap().len(), 1);
        let wrapper = format!(r#"{{"results":[{hit}]}}"#);
        let parsed = parse_search_json(&wrapper).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].line, Some(7));
    }

    #[test]
    fn ignores_missing_or_zero_search_locations() {
        let missing = parse_search_json(r#"{"file":"notes.md","score":0.4}"#).unwrap();
        let zero = parse_search_json(r#"{"file":"notes.md","line":0,"score":0.4}"#).unwrap();
        assert_eq!(missing[0].line, None);
        assert_eq!(zero[0].line, None);
    }

    #[test]
    fn atomic_write_replaces_existing_file_completely() {
        let path =
            std::env::temp_dir().join(format!("memedesk-atomic-{}.json", std::process::id()));
        std::fs::write(&path, "old").unwrap();
        atomic_write(&path, b"new contents").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new contents");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn preserves_source_lines_that_look_like_cli_line_numbers() {
        let sample = "notes.md\n---\n\n1: Heading\n2024: keep this prefix\n";
        let doc = parse_get_doc("notes.md", sample);
        assert_eq!(doc.body, "1: Heading\n2024: keep this prefix");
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

    #[tokio::test]
    async fn task_log_lines_are_bounded() {
        let input = vec![b'x'; MAX_TASK_LOG_LINE_BYTES * 2];
        let mut reader = BufReader::new(input.as_slice());
        let mut skip_lf = false;
        let line = read_task_line(&mut reader, &mut skip_lf)
            .await
            .unwrap()
            .unwrap();
        assert!(line.len() <= MAX_TASK_LOG_LINE_BYTES);
        assert!(line.ends_with("[line truncated]"));
        assert!(
            read_task_line(&mut reader, &mut skip_lf)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn task_spawn_failure_recovers_running_state() {
        let bin = std::env::temp_dir().join(format!(
            "memedesk-invalid-engine-{}.exe",
            std::process::id()
        ));
        std::fs::write(&bin, b"not an executable").unwrap();
        let settings_path = std::env::temp_dir().join(format!(
            "memedesk-task-settings-{}.json",
            std::process::id()
        ));
        let state = AppState::with_settings_path(settings_path, None, None);
        state.settings.lock().await.custom_meme_bin = Some(bin.to_string_lossy().into_owned());

        let result = start_streaming_task(
            Arc::clone(&state),
            "pull".to_owned(),
            vec!["pull".to_owned()],
        )
        .await;
        assert!(result.is_err());
        let task = state.task.lock().await;
        assert!(!task.running);
        assert_eq!(task.last_status, "error");
        assert!(
            task.logs
                .back()
                .is_some_and(|line| line.contains("Failed to start task"))
        );
        let _ = std::fs::remove_file(bin);
    }

    #[test]
    fn remove_index_db_files_preserves_models_yaml_and_other_indexes() {
        let dir = std::env::temp_dir().join(format!("memedesk-reset-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let models = dir.join("models");
        std::fs::create_dir_all(&models).unwrap();

        let target_db = dir.join("work.sqlite");
        let target_wal = dir.join("work.sqlite-wal");
        let target_shm = dir.join("work.sqlite-shm");
        let other_db = dir.join("personal.sqlite");
        let target_yml = dir.join("work.yml");
        let model_file = models.join("embedding.gguf");

        for f in [
            &target_db,
            &target_wal,
            &target_shm,
            &other_db,
            &target_yml,
            &model_file,
        ] {
            std::fs::write(f, b"dummy").unwrap();
        }

        let removed = remove_index_db_files(&target_db).unwrap();
        assert_eq!(removed.len(), 3);
        assert!(!target_db.exists());
        assert!(!target_wal.exists());
        assert!(!target_shm.exists());
        assert!(other_db.is_file());
        assert!(target_yml.is_file());
        assert!(model_file.is_file());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_index_names_strictly() {
        for valid in ["index", "e2etest", "notes_2026-Q4.v1", "A"] {
            assert!(is_valid_index_name(valid), "expected valid: {valid}");
        }
        for invalid in [
            "",
            "../evil",
            "a/b",
            "a\\b",
            "bad index!",
            "-flag",
            ".hidden",
            "a..b",
            "C:evil",
        ] {
            assert!(!is_valid_index_name(invalid), "expected invalid: {invalid}");
        }
        assert!(!is_valid_index_name(&"a".repeat(65)));
    }

    #[tokio::test]
    async fn read_task_line_splits_cr_lf_and_strips_ansi() {
        let input = b"\x1b[?25lstep 1\rstep 2\r\n\x1b[32mdone\x1b[0m\x1b[?25h\n";
        let mut reader = BufReader::new(input.as_slice());
        let mut skip_lf = false;
        let l1 = read_task_line(&mut reader, &mut skip_lf)
            .await
            .unwrap()
            .unwrap();
        let l2 = read_task_line(&mut reader, &mut skip_lf)
            .await
            .unwrap()
            .unwrap();
        let l3 = read_task_line(&mut reader, &mut skip_lf)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(l1, "step 1");
        assert_eq!(l2, "step 2");
        assert_eq!(l3, "done");
        assert!(
            read_task_line(&mut reader, &mut skip_lf)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn release_asset_info_includes_sha256_hex() {
        if let Some((_, url, sha)) = release_asset_info() {
            assert!(url.starts_with("https://github.com/qntx/meme/releases/download/"));
            assert_eq!(sha.len(), 64);
            assert!(sha.chars().all(|c| c.is_ascii_hexdigit()));
        }
    }

    #[tokio::test]
    async fn stop_mcp_http_returns_false_when_child_already_exited() {
        let state = AppState::with_settings_path(
            std::env::temp_dir().join(format!("memedesk-stop-test-{}.json", std::process::id())),
            None,
            None,
        );
        let child = if cfg!(windows) {
            Command::new("cmd").args(["/C", "exit", "0"]).spawn()
        } else {
            Command::new("sh").args(["-c", "exit 0"]).spawn()
        }
        .unwrap();
        state.mcp.lock().await.child = Some(child);
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        assert!(!stop_mcp_http(&state).await.unwrap());
    }
}
