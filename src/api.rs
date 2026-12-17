//! Axum HTTP/SSE API handlers for the embedded MemeDesk WebUI.

use std::convert::Infallible;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Json, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::engine::{
    AppState, CollectionInfo, Settings, StatusSummary, check_mcp_health,
    download_official_engine, parse_collections, parse_doctor, parse_get_doc, parse_search_json,
    parse_status, resolve_meme_binary, run_capture, save_settings, start_mcp_http,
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
    pub mcp_running: bool,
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

    let mut collections = Vec::new();
    let mut status = StatusSummary::default();

    if let Some(bin_path) = bin.as_deref() {
        if let Ok((0, out, _)) = run_capture(bin_path, &settings, &["collection", "list"]).await {
            collections = parse_collections(&out);
        }
        if let Ok((0, out, _)) = run_capture(bin_path, &settings, &["status"]).await {
            status = parse_status(&out);
        }
    }

    let (mcp_running, mcp_port, mcp_uptime) = check_mcp_health(&state).await;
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
        mcp_running,
        mcp_port,
        mcp_uptime,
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
    pub mcp_port: Option<u16>,
    pub index_name: Option<String>,
    pub custom_meme_bin: Option<String>,
    pub lang: Option<String>,
}

pub async fn post_settings(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UpdateSettingsReq>,
) -> Response {
    let mut s = state.settings.lock().await;
    if let Some(v) = req.use_hf_mirror {
        s.use_hf_mirror = v;
    }
    if let Some(v) = req.force_cpu {
        s.force_cpu = v;
    }
    if let Some(v) = req.mcp_port
        && v >= 1024
    {
        s.mcp_port = v;
    }
    if let Some(v) = req.index_name {
        let t = v.trim();
        s.index_name = if t.is_empty() { None } else { Some(t.to_owned()) };
    }
    if let Some(v) = req.custom_meme_bin {
        let t = v.trim();
        s.custom_meme_bin = if t.is_empty() { None } else { Some(t.to_owned()) };
    }
    if let Some(v) = req.lang {
        s.lang = v;
    }
    if let Err(e) = save_settings(&state.settings_path, &s) {
        return err_json(StatusCode::INTERNAL_SERVER_ERROR, e);
    }
    Json(json!({ "ok": true, "settings": *s })).into_response()
}

#[derive(Deserialize)]
pub struct DownloadEngineReq {
    pub mirror_prefix: Option<String>,
}

pub async fn post_engine_download(
    State(state): State<Arc<AppState>>,
    Json(req): Json<DownloadEngineReq>,
) -> Response {
    match download_official_engine(&state.http, req.mirror_prefix.as_deref()).await {
        Ok(path) => Json(json!({ "ok": true, "path": path.display().to_string() })).into_response(),
        Err(e) => err_json(StatusCode::BAD_GATEWAY, e),
    }
}

#[derive(Deserialize)]
pub struct SearchReq {
    pub query: String,
    pub mode: Option<String>, // "search" | "vsearch" | "query"
    pub collection: Option<String>,
    pub limit: Option<usize>,
}

pub async fn post_search(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SearchReq>,
) -> Response {
    let query_text = req.query.trim();
    if query_text.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "Query cannot be empty");
    }
    let mode = req.mode.as_deref().unwrap_or("search");
    let subcmd = match mode {
        "vsearch" => "vsearch",
        "query" => "query",
        _ => "search",
    };

    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };

    // Prefer warm REST endpoint on live MCP HTTP server for `vsearch`/`query` hybrid queries
    if subcmd == "query" {
        let (mcp_up, port, _) = check_mcp_health(&state).await;
        if mcp_up {
            let limit = req.limit.unwrap_or(15);
            let mut body = json!({
                "searches": [
                    { "type": "lex", "query": query_text },
                    { "type": "vec", "query": query_text }
                ],
                "limit": limit
            });
            if let Some(col) = req.collection.as_deref().filter(|s| !s.is_empty()) {
                body["collections"] = json!([col]);
            }
            if let Ok(resp) = state
                .http
                .post(format!("http://127.0.0.1:{port}/query"))
                .json(&body)
                .send()
                .await
                && resp.status().is_success()
                && let Ok(val) = resp.json::<Value>().await
                && let Some(results) = val.get("results")
                && let Ok(hits) = parse_search_json(&results.to_string())
                && !hits.is_empty()
            {
                let mut s = state.settings.lock().await;
                s.milestones.ran_search = true;
                let _ = save_settings(&state.settings_path, &s);
                return Json(json!({ "ok": true, "mode": mode, "warm": true, "hits": hits }))
                    .into_response();
            }
        }
    }

    let limit_str = req.limit.unwrap_or(15).to_string();
    let mut args: Vec<&str> = vec![subcmd, query_text, "--format", "json", "-n", &limit_str];
    let col_owned;
    if let Some(col) = req.collection.as_deref().filter(|s| !s.is_empty()) {
        col_owned = col.to_owned();
        args.push("-c");
        args.push(&col_owned);
    }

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
                    Json(json!({ "ok": true, "mode": mode, "warm": false, "hits": hits }))
                        .into_response()
                }
                Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
            }
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

#[derive(Deserialize)]
pub struct DocQuery {
    pub path: String,
}

pub async fn get_doc(State(state): State<Arc<AppState>>, Query(q): Query<DocQuery>) -> Response {
    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };
    match run_capture(&bin, &settings, &["get", q.path.trim()]).await {
        Ok((0, out, _)) => {
            let doc = parse_get_doc(q.path.trim(), &out);
            Json(json!({ "ok": true, "doc": doc })).into_response()
        }
        Ok((_, out, err)) => {
            let msg = if err.trim().is_empty() { out } else { err };
            err_json(StatusCode::NOT_FOUND, msg.trim().to_owned())
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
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
    if path_str.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "Folder path is required");
    }
    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };

    let mut args = vec!["collection", "add", path_str];
    let name_owned;
    if let Some(n) = req.name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        name_owned = n.to_owned();
        args.push("--name");
        args.push(&name_owned);
    }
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
        other => return err_json(StatusCode::BAD_REQUEST, format!("Unknown task kind: {other}")),
    };
    match start_streaming_task(Arc::clone(&state), req.kind, args).await {
        Ok(job_id) => Json(json!({ "ok": true, "job_id": job_id })).into_response(),
        Err(e) => err_json(StatusCode::CONFLICT, e),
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
        Err(_) => None,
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

pub async fn post_skill_install(State(state): State<Arc<AppState>>) -> Response {
    let settings = state.settings.lock().await.clone();
    let Some(bin) = resolve_meme_binary(&settings) else {
        return err_json(StatusCode::PRECONDITION_FAILED, "meme binary not found");
    };
    match run_capture(&bin, &settings, &["skill", "install", "--global", "--yes"]).await {
        Ok((0, out, _)) => Json(json!({ "ok": true, "output": out })).into_response(),
        Ok((_, out, err)) => {
            let msg = if err.trim().is_empty() { out } else { err };
            err_json(StatusCode::BAD_REQUEST, msg.trim().to_owned())
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e),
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
        .route("/api/mcp/start", post(post_mcp_start))
        .route("/api/mcp/stop", post(post_mcp_stop))
        .route("/api/mcp/configs", get(get_mcp_configs))
        .route("/api/mcp/apply", post(post_mcp_apply))
        .route("/api/skills/install", post(post_skill_install))
        .route("/api/doctor", get(get_doctor))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn state_endpoint_returns_json() {
        let state = AppState::new(None, None);
        let app = build_api_router(state);
        let resp = app
            .oneshot(Request::builder().uri("/api/state").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }
}
