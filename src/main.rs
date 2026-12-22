//! MemeDesk — Single-binary local WebUI and 1-click AI MCP configurator for qntx/meme.

mod api;
mod engine;
mod mcp_config;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderName, HeaderValue, Request, StatusCode, Uri, header};
use axum::middleware::{self, Next};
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

async fn local_security_middleware(
    State(port): State<u16>,
    request: Request<axum::body::Body>,
    next: Next,
) -> Response {
    let allowed_hosts = [
        format!("127.0.0.1:{port}"),
        format!("localhost:{port}"),
        format!("[::1]:{port}"),
    ];
    let host_ok = request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|host| {
            allowed_hosts
                .iter()
                .any(|allowed| host.eq_ignore_ascii_case(allowed))
        });
    let origin_ok = request.headers().get(header::ORIGIN).map_or(true, |value| {
        value.to_str().is_ok_and(|origin| {
            [
                format!("http://127.0.0.1:{port}"),
                format!("http://localhost:{port}"),
                format!("http://[::1]:{port}"),
            ]
            .iter()
            .any(|allowed| origin.eq_ignore_ascii_case(allowed))
        })
    });
    let has_origin = request.headers().contains_key(header::ORIGIN);
    if !host_ok || (has_origin && !origin_ok) {
        return (StatusCode::FORBIDDEN, "Request origin is not allowed").into_response();
    }

    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        HeaderName::from_static("content-security-policy"),
        HeaderValue::from_static("default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; object-src 'none'; base-uri 'self'; frame-ancestors 'none'; connect-src 'self'; form-action 'self'"),
    );
    response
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
    if cli
        .index
        .as_deref()
        .is_some_and(|name| !crate::engine::is_valid_index_name(name))
    {
        eprintln!(
            "Invalid index name; use 1-64 letters, digits, dots, underscores, or hyphens, beginning with a letter or digit."
        );
        std::process::exit(2);
    }
    if let Some(bin) = cli.meme_bin.as_deref()
        && (bin.trim().is_empty()
            || bin.chars().any(char::is_control)
            || !std::path::Path::new(bin.trim()).is_file())
    {
        eprintln!("Invalid meme executable path; --meme-bin must point to an existing file.");
        std::process::exit(2);
    }
    let state = AppState::new(cli.index, cli.meme_bin);

    let addr = SocketAddr::from(([127, 0, 0, 1], cli.port));
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind http://{addr}: {e}");
            std::process::exit(1);
        }
    };

    let bound_addr = listener.local_addr().unwrap_or(addr);
    let app = Router::new()
        .merge(api::build_api_router(Arc::clone(&state)))
        .fallback(static_handler)
        .layer(middleware::from_fn_with_state(
            bound_addr.port(),
            local_security_middleware,
        ));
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
