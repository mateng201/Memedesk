//! MemeDesk — Single-binary local WebUI and 1-click AI MCP configurator for qntx/meme.

mod api;
mod engine;
mod mcp_config;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use clap::Parser;
use rust_embed::Embed;

use crate::engine::{AppState, stop_mcp_http};

#[derive(Embed)]
#[folder = "ui/"]
struct UiAssets;

#[derive(Parser, Debug)]
#[command(
    name = "meme-desk",
    version,
    about = "Zero-CLI-threshold WebUI & MCP launcher for qntx/meme"
)]
struct Cli {
    /// Port to serve the MemeDesk WebUI
    #[arg(long, default_value_t = 8182)]
    port: u16,

    /// Do not open the browser automatically on startup
    #[arg(long)]
    no_browser: bool,

    /// Named meme index (forwarded via `--index`)
    #[arg(long)]
    index: Option<String>,

    /// Explicit path to the `meme` executable
    #[arg(long)]
    meme_bin: Option<String>,
}

async fn static_handler(uri: Uri) -> Response {
    let raw_path = uri.path().trim_start_matches('/');
    let path = if raw_path.is_empty() {
        "index.html"
    } else {
        raw_path
    };
    match UiAssets::get(path) {
        Some(content) => {
            let mime = match path.rsplit('.').next() {
                Some("html") => "text/html; charset=utf-8",
                Some("css") => "text/css; charset=utf-8",
                Some("js") => "application/javascript; charset=utf-8",
                Some("svg") => "image/svg+xml",
                Some("png") => "image/png",
                _ => "application/octet-stream",
            };
            ([(header::CONTENT_TYPE, mime)], content.data).into_response()
        }
        None => (StatusCode::NOT_FOUND, "Not Found").into_response(),
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let state = AppState::new(cli.index, cli.meme_bin);

    let app = Router::new()
        .merge(api::build_api_router(Arc::clone(&state)))
        .fallback(static_handler);

    let addr = SocketAddr::from(([127, 0, 0, 1], cli.port));
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind http://{addr}: {e}");
            std::process::exit(1);
        }
    };

    let bound_addr = listener.local_addr().unwrap_or(addr);
    let url = format!("http://{bound_addr}");
    println!("MemeDesk running at {url}");
    println!("Press Ctrl+C to stop (managed MCP daemon will also be stopped).");

    if !cli.no_browser {
        let _ = open::that(&url);
    }

    let shutdown_state = Arc::clone(&state);
    let server = axum::serve(listener, app).with_graceful_shutdown(async move {
        let _ = tokio::signal::ctrl_c().await;
        println!("\nShutting down MemeDesk...");
        let _ = stop_mcp_http(&shutdown_state).await;
    });

    if let Err(e) = server.await {
        eprintln!("Server error: {e}");
    }
}
