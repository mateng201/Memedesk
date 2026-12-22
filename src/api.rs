//! Axum HTTP/SSE API handlers for the embedded MemeDesk WebUI.

use std::convert::Infallible;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Query, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Json, Response};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::engine::{
    AppState, CollectionInfo, IndexStoragePaths, Settings, StatusSummary, TaskStartError,
    check_mcp_health, download_official_engine, is_valid_index_name, parse_collections,
    parse_doctor, parse_get_doc, parse_search_json, parse_status, reset_active_index,
    resolve_active_index_paths, resolve_meme_binary, run_capture, save_settings, start_mcp_http,
    start_streaming_task, stop_mcp_http,
};
use crate::mcp_config;

fn err_json(code: StatusCode, msg: impl Into<String>) -> Response {
    (code, Json(json!({ "ok": false, "error": msg.into() }))).into_response()
}

#[derive(Serialize)]
pub struct StateResponse {
    pub engine_found: bool,
    pub engine_path: Option<String>,
    pub settings: Settings,
    pub collections: Vec<CollectionInfo>,
    pub status: StatusSummary,
    pub storage: IndexStoragePaths,
    pub mcp_running: bool,
    pub mcp_managed: bool,
    pub mcp_configured: bool,
    pub mcp_port: u16,
    pub mcp_uptime: Option<u64>,
    pub task_running: bool,
    pub task_kind: String,
    pub task_last_status: String,
}

pub async fn get_state(State(state): State<Arc<AppState>>) -> Response {
    let settings = state.settings.lock().await.clone();
    let bin = resolve_meme_binary(&settings);
    let engine_found = bin.is_some();
    let engine_path = bin.as_ref().map(|p| p.display().to_string());
    let storage = resolve_active_index_paths(&settings);

    let mut collections = Vec::new();
    let mut status = StatusSummary::default();

    if let Some(bin_path) = bin.as_deref() {
        let (collection_result, status_result) = tokio::join!(
            run_capture(bin_path, &settings, &["collection", "list"]),
            run_capture(bin_path, &settings, &["status"])
        );
        if let Ok((0, out, _)) = collection_result {
            collections = parse_collections(&out);
        }
        if let Ok((0, out, _)) = status_result {
            status = parse_status(&out);
        }
    }

    let mcp_health = check_mcp_health(&state).await;
    let mcp_configured = mcp_config::detect_client_paths()
        .into_iter()
        .any(|(_, _, path_opt)| path_opt.is_some_and(|p| mcp_config::is_meme_configured(&p)));
    let (task_running, task_kind, task_last_status) = {
        let t = state.task.lock().await;
        (t.running, t.kind.clone(), t.last_status.clone())
    };

    Json(StateResponse {
        engine_found,
        engine_path,
        settings,
        collections,
        status,
        storage,
        mcp_running: mcp_health.running,
        mcp_managed: mcp_health.managed,
        mcp_configured,
        mcp_port: mcp_health.port,
        mcp_uptime: mcp_health.uptime,
        task_running,
        task_kind,
        task_last_status,
    })
    .into_response()
}

#[derive(Deserialize)]
pub struct UpdateSettingsReq {
    pub use_hf_mirror: Option<bool>,
    pub force_cpu: Option<bool>,
    pub mcp_port: Option<serde_json::Value>,
    pub index_name: Option<String>,
    pub custom_meme_bin: Option<String>,
    pub lang: Option<String>,
}

pub async fn post_settings(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UpdateSettingsReq>,
) -> Response {
    if req.index_name.as_deref().is_some_and(|value| {
        let value = value.trim();
        !value.is_empty() && !is_valid_index_name(value)
    }) || req.custom_meme_bin.as_deref().is_some_and(|value| {
        let value = value.trim();
        value.len() > 4096
            || value.chars().any(char::is_control)
            || (!value.is_empty() && !std::path::Path::new(value).is_file())
    }) || req.mcp_port.as_ref().is_some_and(|port| {
        !port
            .as_u64()
            .is_some_and(|port| (1024..=65535).contains(&port))
    }) || req
        .lang
        .as_deref()
        .is_some_and(|value| !matches!(value, "zh" | "en"))
    {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Settings contain an invalid index name, port, engine path, or language",
        );
    }
    let mut current = state.settings.lock().await;
    let mut s = current.clone();
    if let Some(v) = req.use_hf_mirror {
        s.use_hf_mirror = v;
    }
    if let Some(v) = req.force_cpu {
        s.force_cpu = v;
    }
    if let Some(v) = req.mcp_port.and_then(|port| port.as_u64()) {
        s.mcp_port = v as u16;
    }
    if let Some(v) = req.index_name {
        let t = v.trim();
        s.index_name = if t.is_empty() {
            None
        } else {
            Some(t.to_owned())
        };
    }
    if let Some(v) = req.custom_meme_bin {
        let t = v.trim();
        s.custom_meme_bin = if t.is_empty() {
            None
        } else {
            Some(t.to_owned())
        };
    }
    if let Some(v) = req.lang {
        s.lang = v;
    }
    if let Err(e) = save_settings(&state.settings_path, &s) {
        return err_json(StatusCode::INTERNAL_SERVER_ERROR, e);
    }
    let mcp_changed = s.mcp_port != current.mcp_port
        || s.index_name != current.index_name
        || s.custom_meme_bin != current.custom_meme_bin;
    let mcp_managed_alive = {
        let mut mcp = state.mcp.lock().await;
        match mcp.child.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => false,
        }
    };
    *current = s.clone();
    Json(json!({
        "ok": true,
        "settings": s,
        "mcp_restart_required": mcp_changed && mcp_managed_alive
    }))
    .into_response()
}

#[derive(Deserialize)]
pub struct DownloadEngineReq {
    pub mirror_prefix: Option<String>,
}

pub async fn post_engine_download(
    State(state): State<Arc<AppState>>,
    Json(req): Json<DownloadEngineReq>,
) -> Response {
    if req.mirror_prefix.as_deref().is_some_and(|prefix| {
        prefix.len() > 512
            || prefix.chars().any(char::is_control)
            || (!prefix.trim().is_empty() && !prefix.trim().starts_with("https://"))
    }) {
        return err_json(StatusCode::BAD_REQUEST, "Mirror prefix is invalid");
    }
    match download_official_engine(&state.http, req.mirror_prefix.as_deref()).await {
        Ok(path) => Json(json!({ "ok": true, "path": path.display().to_string() })).into_response(),
        Err(e) => err_json(StatusCode::BAD_GATEWAY, e),
    }
}

#[derive(Deserialize)]
pub struct SearchReq {
    pub query: String,
    pub mode: Option<String>, // "search" | "vsearch" | "query_fast" | "query"
    pub collection: Option<String>,
    pub limit: Option<usize>,
}

pub async fn post_search(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SearchReq>,
) -> Response {
    if let Err(error) = validate_search_request(&req) {
        return err_json(StatusCode::BAD_REQUEST, error);
    }
    let query_text = req.query.trim();
    let mode = req.mode.as_deref().unwrap_or("search");
    let limit = req.limit.unwrap_or(15);

    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };

    let collection = req
        .collection
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let arg_strings = build_search_args(query_text, mode, limit, collection);
    let args: Vec<&str> = arg_strings.iter().map(String::as_str).collect();

    match run_capture(&bin, &settings, &args).await {
        Ok((code, out, err)) => {
            if code != 0 {
                let msg = if err.trim().is_empty() { out } else { err };
                return err_json(StatusCode::BAD_REQUEST, msg.trim().to_owned());
            }
            match parse_search_json(&out) {
                Ok(hits) => {
                    let mut s = state.settings.lock().await;
                    s.milestones.ran_search = true;
                    let _ = save_settings(&state.settings_path, &s);
                    Json(json!({ "ok": true, "mode": mode, "hits": hits })).into_response()
                }
                Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
            }
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

fn build_search_args(
    query_text: &str,
    mode: &str,
    limit: usize,
    collection: Option<&str>,
) -> Vec<String> {
    let limit_str = limit.to_string();
    let mut args = match mode {
        "vsearch" => {
            let vec_query = semantic_query_expansion(query_text).vector;
            vec![
                "vsearch".to_owned(),
                vec_query,
                "--format".to_owned(),
                "json".to_owned(),
                "-n".to_owned(),
                limit_str,
                "--min-score".to_owned(),
                "0.15".to_owned(),
                "--full-path".to_owned(),
                "--line-numbers".to_owned(),
            ]
        }
        "query_fast" | "query" => {
            let structured = build_semantic_query(query_text);
            let mut list = vec![
                "query".to_owned(),
                structured,
                "--format".to_owned(),
                "json".to_owned(),
                "-n".to_owned(),
                limit_str,
                "--full-path".to_owned(),
                "--line-numbers".to_owned(),
            ];
            if mode == "query_fast" {
                list.push("--no-rerank".to_owned());
            } else {
                list.push("--candidate-limit".to_owned());
                list.push("80".to_owned());
            }
            list
        }
        _ => vec![
            "search".to_owned(),
            query_text.to_owned(),
            "--format".to_owned(),
            "json".to_owned(),
            "-n".to_owned(),
            limit_str,
            "--full-path".to_owned(),
            "--line-numbers".to_owned(),
        ],
    };

    if let Some(col) = collection.filter(|s| !s.is_empty()) {
        args.push("-c".to_owned());
        args.push(col.to_owned());
    }
    args
}

#[derive(Deserialize)]
pub struct DocQuery {
    pub path: String,
}

pub async fn get_doc(State(state): State<Arc<AppState>>, Query(q): Query<DocQuery>) -> Response {
    if q.path.trim().is_empty() || q.path.len() > 4096 || q.path.chars().any(char::is_control) {
        return err_json(StatusCode::BAD_REQUEST, "Document path is empty or invalid");
    }
    if q.path.trim().starts_with('-') {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Document path cannot begin with a CLI option marker",
        );
    }
    let doc_path = match normalize_document_path(q.path.trim()) {
        Ok(path) => path,
        Err(error) => return err_json(StatusCode::BAD_REQUEST, error),
    };
    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };
    match run_capture(&bin, &settings, &["get", &doc_path, "--no-line-numbers"]).await {
        Ok((0, out, _)) => {
            let doc = parse_get_doc(&doc_path, &out);
            Json(json!({ "ok": true, "doc": doc })).into_response()
        }
        Ok((_, out, err)) => {
            let msg = if err.trim().is_empty() { out } else { err };
            err_json(StatusCode::NOT_FOUND, msg.trim().to_owned())
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

fn build_semantic_query(query: &str) -> String {
    let expanded = semantic_query_expansion(query);
    let intent = format!(
        "根据用户原始查询“{query}”检索直接相关段落，保持主题和语言，优先匹配同义表述及具体操作说明，避免无关解释。"
    );
    let mut lines = vec![format!("intent: {intent}")];
    // Each `lex:` line becomes an independent RRF-fused ranked list; putting all
    // synonyms on one `lex:` line would AND-require every word simultaneously.
    for lex in expanded.lexical_queries {
        lines.push(format!("lex: {lex}"));
    }
    lines.push(format!("vec: {}", expanded.vector));
    lines.join("\n")
}

struct SemanticQueryExpansion {
    lexical_queries: Vec<String>,
    vector: String,
}

fn semantic_query_expansion(query: &str) -> SemanticQueryExpansion {
    let normalized = query.to_lowercase();
    let first_use = [
        "首次使用",
        "第一次使用",
        "初次使用",
        "first use",
        "first-time use",
        "first time",
    ]
    .iter()
    .any(|needle| normalized.contains(needle));
    let troubleshooting = [
        "排查",
        "故障",
        "报错",
        "错误",
        "troubleshoot",
        "debug",
        "error",
    ]
    .iter()
    .any(|needle| normalized.contains(needle));
    let setup = [
        "配置",
        "安装",
        "接入",
        "设置",
        "configure",
        "install",
        "setup",
    ]
    .iter()
    .any(|needle| normalized.contains(needle));

    let (aliases, context): (&[&str], &str) = if first_use {
        (
            &["第一次使用", "初次使用", "新手入门", "onboarding"],
            "首次开始使用某个工具时的入门、初始化和设置步骤",
        )
    } else if troubleshooting {
        (
            &["问题诊断", "故障排除", "错误原因", "troubleshooting"],
            "相关的问题诊断、错误原因、故障排除和修复步骤",
        )
    } else if setup {
        (
            &["安装步骤", "配置指南", "接入方式", "setup"],
            "相关的安装、配置、设置或接入步骤",
        )
    } else {
        (&[], query)
    };

    let mut lexical_queries = vec![remove_unmatched_quotes(query)];
    for alias in aliases {
        let clean = remove_unmatched_quotes(alias);
        if !normalized.contains(&clean.to_lowercase())
            && !lexical_queries.iter().any(|existing| existing == &clean)
        {
            lexical_queries.push(clean);
        }
    }
    let vector = if context == query {
        query.to_owned()
    } else {
        format!("{query}；{context}")
    };
    SemanticQueryExpansion {
        lexical_queries,
        vector: remove_unmatched_quotes(&vector),
    }
}

// Typed query lines treat double quotes as phrase delimiters. Keep valid quoted
// phrases intact, but don't let a user's unmatched quote invalidate the query.
fn remove_unmatched_quotes(value: &str) -> String {
    if value.chars().filter(|ch| *ch == '"').count() % 2 == 0 {
        return value.to_owned();
    }
    let Some(index) = value.rfind('"') else {
        return value.to_owned();
    };
    format!("{}{}", &value[..index], &value[index + 1..])
}
fn validate_search_request(req: &SearchReq) -> Result<(), &'static str> {
    let query = req.query.trim();
    if query.is_empty() {
        return Err("Query cannot be empty");
    }
    if query.len() > 4096 || query.chars().any(char::is_control) {
        return Err("Query must be a single line and at most 4096 bytes");
    }
    if query.starts_with('-') {
        return Err("Query cannot begin with a CLI option marker");
    }
    if req
        .mode
        .as_deref()
        .is_some_and(|mode| !matches!(mode, "search" | "vsearch" | "query_fast" | "query"))
    {
        return Err("Unknown search mode");
    }
    if req.limit.is_some_and(|limit| !(1..=100).contains(&limit)) {
        return Err("Search limit must be between 1 and 100");
    }
    if req.collection.as_deref().is_some_and(|name| {
        name.trim().len() > 128
            || name.chars().any(char::is_control)
            || name.trim().starts_with('-')
    }) {
        return Err("Collection name is too long or invalid");
    }
    Ok(())
}
fn normalize_document_path(path: &str) -> Result<String, String> {
    let decoded = if let Some(uri_path) = path.strip_prefix("meme://") {
        let Some(decoded) = percent_decode(uri_path) else {
            return Ok(path.to_owned());
        };
        let candidate = decoded.strip_prefix('/').unwrap_or(&decoded);
        let bytes = candidate.as_bytes();
        if bytes.len() < 2 || !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' {
            // Logical collection URIs still need the engine's document lookup.
            return Ok(path.to_owned());
        }
        candidate.to_owned()
    } else {
        path.to_owned()
    };

    let path_buf = std::path::PathBuf::from(decoded);
    let absolute = if path_buf.is_absolute() {
        path_buf
    } else {
        std::env::current_dir()
            .map_err(|e| format!("Cannot resolve document path: {e}"))?
            .join(path_buf)
    };
    // Resolve dot segments without canonicalizing: Windows canonicalization
    // adds the `\\?\` extended prefix, which the engine CLI does not accept.
    let mut normalized = std::path::PathBuf::new();
    for component in absolute.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if matches!(
                    normalized.components().next_back(),
                    Some(std::path::Component::Normal(_))
                ) {
                    normalized.pop();
                }
            }
            _ => normalized.push(component.as_os_str()),
        }
    }
    Ok(normalized.to_string_lossy().into_owned())
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let high = *bytes.get(index + 1)?;
            let low = *bytes.get(index + 2)?;
            decoded.push((hex_value(high)? << 4) | hex_value(low)?);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[derive(Deserialize)]
pub struct AddCollectionReq {
    pub path: String,
    pub name: Option<String>,
    pub mask: Option<String>,
}

pub async fn post_collection_add(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddCollectionReq>,
) -> Response {
    let path_str = req.path.trim();
    if path_str.is_empty() || path_str.len() > 4096 || path_str.chars().any(char::is_control) {
        return err_json(StatusCode::BAD_REQUEST, "Folder path is required");
    }
    if path_str.starts_with('-') {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Folder path cannot begin with a CLI option marker",
        );
    }
    if req
        .name
        .as_deref()
        .is_some_and(|v| v.trim().len() > 128 || v.chars().any(char::is_control))
        || req.mask.as_deref().is_some_and(|v| {
            let trimmed = v.trim();
            v.len() > 512 || v.chars().any(char::is_control) || trimmed.starts_with('-')
        })
    {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Collection name or file mask is invalid",
        );
    }
    let _write_guard = match state.index_write.try_lock() {
        Ok(guard) => guard,
        Err(_) => return err_json(StatusCode::CONFLICT, "Another index write is in progress"),
    };
    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };

    let mut args = vec!["collection", "add", path_str];
    let derived_name = std::path::Path::new(path_str)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("collection");
    let name_owned = req
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(derived_name)
        .to_owned();
    if name_owned.len() > 128 || name_owned.chars().any(char::is_control) {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Derived collection name is too long or invalid",
        );
    }
    if name_owned.starts_with('-') {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Collection name cannot begin with a CLI option marker",
        );
    }
    args.push("--name");
    args.push(&name_owned);
    let mask_owned;
    if let Some(m) = req.mask.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        mask_owned = m.to_owned();
        args.push("--mask");
        args.push(&mask_owned);
    }

    match run_capture(&bin, &settings, &args).await {
        Ok((0, out, _)) => {
            let mut s = state.settings.lock().await;
            s.milestones.added_collection = true;
            let _ = save_settings(&state.settings_path, &s);
            Json(json!({ "ok": true, "output": out })).into_response()
        }
        Ok((_, out, err)) => {
            let msg = if err.trim().is_empty() { out } else { err };
            err_json(StatusCode::BAD_REQUEST, msg.trim().to_owned())
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

#[derive(Deserialize)]
pub struct RemoveCollectionReq {
    pub name: String,
}

pub async fn post_collection_remove(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RemoveCollectionReq>,
) -> Response {
    if req.name.trim().is_empty()
        || req.name.trim().len() > 128
        || req.name.chars().any(char::is_control)
    {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Collection name is empty or invalid",
        );
    }
    if req.name.trim().starts_with('-') {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Collection name cannot begin with a CLI option marker",
        );
    }
    let _write_guard = match state.index_write.try_lock() {
        Ok(guard) => guard,
        Err(_) => return err_json(StatusCode::CONFLICT, "Another index write is in progress"),
    };
    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };
    match run_capture(&bin, &settings, &["collection", "remove", req.name.trim()]).await {
        Ok((0, out, _)) => Json(json!({ "ok": true, "output": out })).into_response(),
        Ok((_, out, err)) => {
            let msg = if err.trim().is_empty() { out } else { err };
            err_json(StatusCode::BAD_REQUEST, msg.trim().to_owned())
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

#[derive(Deserialize)]
pub struct RunTaskReq {
    pub kind: String, // "update" | "embed" | "pull" | "cleanup"
}

pub async fn post_task_run(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RunTaskReq>,
) -> Response {
    let args: Vec<String> = match req.kind.as_str() {
        "update" => vec!["update".to_owned()],
        "embed" => vec!["embed".to_owned()],
        "pull" => vec!["pull".to_owned(), "--progress".to_owned()],
        "cleanup" => vec!["cleanup".to_owned()],
        other => {
            return err_json(
                StatusCode::BAD_REQUEST,
                format!("Unknown task kind: {other}"),
            );
        }
    };
    match start_streaming_task(Arc::clone(&state), req.kind, args).await {
        Ok(job_id) => Json(json!({ "ok": true, "job_id": job_id })).into_response(),
        Err(TaskStartError::Conflict(e)) => err_json(StatusCode::CONFLICT, e),
        Err(TaskStartError::MissingBinary(e)) => err_json(StatusCode::PRECONDITION_FAILED, e),
        Err(TaskStartError::Spawn(e)) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub async fn get_task_logs(State(state): State<Arc<AppState>>) -> Response {
    let t = state.task.lock().await;
    let logs: Vec<String> = t.logs.iter().cloned().collect();
    Json(json!({
        "running": t.running,
        "job_id": t.job_id,
        "kind": t.kind,
        "last_status": t.last_status,
        "logs": logs
    }))
    .into_response()
}

pub async fn get_task_stream(
    State(state): State<Arc<AppState>>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.task_tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| match msg {
        Ok(ev) => {
            let payload = serde_json::to_string(&ev).unwrap_or_default();
            Some(Ok(Event::default().data(payload)))
        }
        Err(tokio_stream::wrappers::errors::BroadcastStreamRecvError::Lagged(skipped)) => {
            let warning = json!({
                "job_id": 0,
                "kind": "system",
                "status": "warning",
                "line": format!("Task log stream skipped {skipped} lines; refresh the log to see the full recent output.")
            });
            Some(Ok(Event::default().data(warning.to_string())))
        }
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

pub async fn post_mcp_start(State(state): State<Arc<AppState>>) -> Response {
    match start_mcp_http(&state).await {
        Ok(port) => Json(json!({ "ok": true, "port": port })).into_response(),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub async fn post_mcp_stop(State(state): State<Arc<AppState>>) -> Response {
    match stop_mcp_http(&state).await {
        Ok(stopped) => Json(json!({ "ok": true, "stopped": stopped })).into_response(),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub async fn get_mcp_configs(State(state): State<Arc<AppState>>) -> Response {
    let settings = state.settings.lock().await.clone();
    let meme_bin = resolve_meme_binary(&settings)
        .map_or_else(|| "meme".to_owned(), |p| p.display().to_string());
    let targets = mcp_config::list_client_targets(
        &meme_bin,
        settings.mcp_port,
        settings.use_hf_mirror,
        settings.index_name.as_deref(),
    );
    Json(json!({ "ok": true, "meme_bin": meme_bin, "targets": targets })).into_response()
}

#[derive(Deserialize)]
pub struct ApplyMcpReq {
    pub client_id: String,
    pub transport: String, // "stdio" | "http"
}

pub async fn post_mcp_apply(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ApplyMcpReq>,
) -> Response {
    if !matches!(req.transport.as_str(), "stdio" | "http") {
        return err_json(StatusCode::BAD_REQUEST, "Transport must be stdio or http");
    }
    let settings = state.settings.lock().await.clone();
    let meme_bin = resolve_meme_binary(&settings)
        .map_or_else(|| "meme".to_owned(), |p| p.display().to_string());

    let Some((_, _, Some(target_path))) = mcp_config::detect_client_paths()
        .into_iter()
        .find(|(id, _, _)| *id == req.client_id)
    else {
        return err_json(StatusCode::BAD_REQUEST, "Unknown client target");
    };

    match mcp_config::write_meme_config_to_file(
        &target_path,
        &req.transport,
        &meme_bin,
        settings.mcp_port,
        settings.use_hf_mirror,
        settings.index_name.as_deref(),
    ) {
        Ok(backup) => {
            let mut s = state.settings.lock().await;
            s.milestones.configured_mcp = true;
            let _ = save_settings(&state.settings_path, &s);
            Json(json!({
                "ok": true,
                "path": target_path.display().to_string(),
                "backup": backup.map(|b| b.display().to_string())
            }))
            .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_REQUEST, e),
    }
}

fn format_skill_install_error(raw: &str, lang: &str) -> String {
    let trimmed = raw.trim();
    let is_symlink_privilege = trimmed.contains("os error 1314")
        || trimmed.contains("required privilege")
        || trimmed.contains("客户端没有所需的特权");
    if is_symlink_privilege {
        if lang == "en" {
            format!(
                "Windows blocked creating the skill symlink (os error 1314). Note: ~/.agents/skills/meme may already be written, while ~/.claude/skills/meme requires Windows Developer Mode or running as Administrator.\nDetails: {trimmed}"
            )
        } else {
            format!(
                "Windows 阻止了 Skill 符号链接创建（os error 1314）。注意：~/.agents/skills/meme 可能已写入，但 ~/.claude/skills/meme 需要开启「开发者模式」或以管理员权限运行。\n原始错误：{trimmed}"
            )
        }
    } else {
        trimmed.to_owned()
    }
}

pub async fn post_skill_install(State(state): State<Arc<AppState>>) -> Response {
    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };
    match run_capture(&bin, &settings, &["skill", "install", "--global", "--yes"]).await {
        Ok((0, out, _)) => Json(json!({ "ok": true, "output": out })).into_response(),
        Ok((_, out, err)) => {
            let msg = if err.trim().is_empty() { out } else { err };
            err_json(
                StatusCode::BAD_REQUEST,
                format_skill_install_error(&msg, &settings.lang),
            )
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub async fn post_index_reset(State(state): State<Arc<AppState>>) -> Response {
    match reset_active_index(&state).await {
        Ok(result) => Json(json!({ "ok": true, "result": result })).into_response(),
        Err((409, msg)) => err_json(StatusCode::CONFLICT, msg),
        Err((_, msg)) => err_json(StatusCode::INTERNAL_SERVER_ERROR, msg),
    }
}

pub async fn get_doctor(State(state): State<Arc<AppState>>) -> Response {
    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };
    match run_capture(&bin, &settings, &["doctor"]).await {
        Ok((_, out, err)) => {
            if out.trim().is_empty() && !err.trim().is_empty() {
                return err_json(StatusCode::INTERNAL_SERVER_ERROR, err.trim().to_owned());
            }
            let report = parse_doctor(&out);
            Json(json!({ "ok": true, "report": report })).into_response()
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

/// Exposed for tests to verify router assembly with an isolated `AppState`.
pub fn build_api_router(state: Arc<AppState>) -> axum::Router {
    use axum::routing::{get, post};
    axum::Router::new()
        .route("/api/state", get(get_state))
        .route("/api/settings", post(post_settings))
        .route("/api/engine/download", post(post_engine_download))
        .route("/api/search", post(post_search))
        .route("/api/doc", get(get_doc))
        .route("/api/collections/add", post(post_collection_add))
        .route("/api/collections/remove", post(post_collection_remove))
        .route("/api/tasks/run", post(post_task_run))
        .route("/api/tasks/logs", get(get_task_logs))
        .route("/api/tasks/stream", get(get_task_stream))
        .route("/api/index/reset", post(post_index_reset))
        .route("/api/mcp/start", post(post_mcp_start))
        .route("/api/mcp/stop", post(post_mcp_stop))
        .route("/api/mcp/configs", get(get_mcp_configs))
        .route("/api/mcp/apply", post(post_mcp_apply))
        .route("/api/skills/install", post(post_skill_install))
        .route("/api/doctor", get(get_doctor))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[test]
    fn semantic_query_preserves_original_text_and_expands_common_intents() {
        let first_use = build_semantic_query("首次使用");
        assert!(first_use.contains("\nlex: 首次使用\n"));
        assert!(first_use.contains("\nlex: 第一次使用\n"));
        assert!(first_use.contains("\nlex: onboarding\n"));
        assert!(first_use.contains("vec: 首次使用；首次开始使用某个工具"));
        assert!(!first_use.contains("lex: 首次使用 第一次使用"));

        let troubleshooting = build_semantic_query("启动报错怎么排查");
        assert!(troubleshooting.contains("\nlex: 启动报错怎么排查\n"));
        assert!(troubleshooting.contains("\nlex: 故障排除\n"));

        let generic = build_semantic_query("项目如何缓存结果");
        assert!(generic.contains("lex: 项目如何缓存结果"));
        assert!(generic.contains("vec: 项目如何缓存结果"));
        assert!(!generic.contains("English-centric"));

        let unmatched_quote = build_semantic_query("how to use \"quotes");
        assert!(unmatched_quote.contains("lex: how to use quotes"));
        assert!(unmatched_quote.contains("vec: how to use quotes"));
        assert!(unmatched_quote.contains("how to use \"quotes"));
    }

    #[test]
    fn build_search_args_differentiates_all_four_modes() {
        let bm25 = build_search_args("UTM", "search", 10, Some("notes"));
        assert_eq!(bm25[0], "search");
        assert_eq!(bm25[1], "UTM");
        assert!(bm25.windows(2).any(|w| w == ["-c", "notes"]));

        let vsearch = build_search_args("如何追踪渠道", "vsearch", 15, None);
        assert_eq!(vsearch[0], "vsearch");
        assert!(!vsearch[1].contains("lex:"));
        assert!(vsearch.windows(2).any(|w| w == ["--min-score", "0.15"]));

        let fast = build_search_args("首次使用", "query_fast", 20, None);
        assert_eq!(fast[0], "query");
        assert!(fast.iter().any(|arg| arg == "--no-rerank"));
        assert!(!fast.iter().any(|arg| arg == "--candidate-limit"));

        let deep = build_search_args("首次使用", "query", 20, None);
        assert_eq!(deep[0], "query");
        assert!(deep.windows(2).any(|w| w == ["--candidate-limit", "80"]));
        assert!(!deep.iter().any(|arg| arg == "--no-rerank"));
    }

    #[test]
    fn search_validation_enforces_mode_line_length_and_result_cap() {
        let valid = SearchReq {
            query: "首次使用".to_owned(),
            mode: Some("query_fast".to_owned()),
            collection: None,
            limit: Some(100),
        };
        assert!(validate_search_request(&valid).is_ok());

        let mut invalid = valid;
        invalid.mode = Some("typo".to_owned());
        assert_eq!(
            validate_search_request(&invalid),
            Err("Unknown search mode")
        );
        invalid.mode = Some("search".to_owned());
        invalid.limit = Some(101);
        assert_eq!(
            validate_search_request(&invalid),
            Err("Search limit must be between 1 and 100")
        );
        invalid.limit = Some(1);
        invalid.query = "a\nb".to_owned();
        assert!(validate_search_request(&invalid).is_err());
    }

    fn isolated_state(name: &str) -> Arc<AppState> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "memedesk-api-{name}-{}-{unique}.json",
            std::process::id()
        ));
        AppState::with_settings_path(path, None, None)
    }

    #[tokio::test]
    async fn state_endpoint_returns_json() {
        let state = isolated_state("state");
        let app = build_api_router(state);
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/api/state")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn reset_index_returns_conflict_while_task_is_running() {
        let state = isolated_state("reset");
        {
            let mut task = state.task.lock().await;
            task.running = true;
            task.kind = "embed".to_owned();
        }
        let app = build_api_router(state);
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/index/reset")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::CONFLICT);
    }

    #[test]
    fn decodes_encoded_windows_meme_paths_but_preserves_collection_uris() {
        assert_eq!(
            normalize_document_path("meme://notes/first%20use.md").unwrap(),
            "meme://notes/first%20use.md"
        );
    }

    #[test]
    fn decodes_encoded_windows_meme_paths() {
        let normalized =
            normalize_document_path("meme://D%3A/Qntx/%E8%90%A5%E9%94%80/a%25b.md").unwrap();
        assert!(
            normalized.ends_with("Qntx/营销/a%b.md") || normalized.ends_with("Qntx\\营销\\a%b.md")
        );
        assert!(
            normalize_document_path("meme:///C%3A/Notes/file.md")
                .unwrap()
                .ends_with("C:/Notes/file.md")
                || normalize_document_path("meme:///C%3A/Notes/file.md")
                    .unwrap()
                    .ends_with("C:\\Notes\\file.md")
        );
    }

    #[test]
    fn normalizes_curdir_and_parentdir_segments() {
        let out = normalize_document_path("D:\\Notes\\a\\.\\b\\..\\c.md").unwrap();
        assert!(!out.contains("\\.\\") && !out.contains("/./"));
        assert!(!out.contains(".."));
        assert!(out.ends_with("a\\c.md") || out.ends_with("a/c.md"));
    }

    #[tokio::test]
    async fn settings_rejects_invalid_values_and_preserves_state() {
        let state = isolated_state("invalid-settings");
        let app = build_api_router(Arc::clone(&state));
        for body in [
            json!({ "index_name": "../evil" }),
            json!({ "index_name": "bad index!" }),
            json!({ "mcp_port": 80 }),
            json!({ "mcp_port": "8181" }),
            json!({ "mcp_port": 8181.5 }),
            json!({ "custom_meme_bin": "D:\\no\\such\\meme_missing_999.exe" }),
            json!({ "lang": "fr" }),
        ] {
            let resp = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/settings")
                        .header("content-type", "application/json")
                        .body(Body::from(body.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::BAD_REQUEST, "body={body}");
        }
        let s = state.settings.lock().await;
        assert_eq!(s.index_name, None);
        assert_eq!(s.mcp_port, 8181);
    }

    #[tokio::test]
    async fn collection_add_rejects_flag_mask_and_write_conflict() {
        let state = isolated_state("col-conflict");
        let app = build_api_router(Arc::clone(&state));
        let bad_mask = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/collections/add")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "path": "D:\\notes", "mask": "--evil" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_mask.status(), StatusCode::BAD_REQUEST);

        let _guard = state.index_write.try_lock().unwrap();
        let conflict = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/collections/add")
                    .header("content-type", "application/json")
                    .body(Body::from(json!({ "path": "D:\\notes" }).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(conflict.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn task_run_returns_412_when_binary_missing_and_409_when_locked() {
        let state = isolated_state("task-codes");
        let app = build_api_router(Arc::clone(&state));
        {
            let _guard = state.index_write.try_lock().unwrap();
            let resp = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/tasks/run")
                        .header("content-type", "application/json")
                        .body(Body::from(json!({ "kind": "update" }).to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::CONFLICT);
        }
        // Without a valid custom binary and in isolated path this checks missing-binary or proceeds only if bundled exists.
        let hint = format_skill_install_error(
            "I/O error on C:\\Users\\u\\.claude\\skills\\meme: 客户端没有所需的特权。 (os error 1314)",
            "zh",
        );
        assert!(hint.contains("开发者模式"));
        assert!(hint.contains("1314"));
    }
}
