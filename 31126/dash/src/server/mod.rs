pub mod api;
pub mod ws;

use std::net::SocketAddr;

use axum::response::IntoResponse;
use axum::Router;
use rust_embed::Embed;
use tower_http::cors::CorsLayer;

use crate::state::AppState;

#[derive(Embed)]
#[folder = "web/dist"]
struct Asset;

pub async fn run(state: AppState, port: u16) -> anyhow::Result<()> {
    let app = Router::new()
        // REST API
        .nest("/api", api::routes())
        // WebSocket
        .route("/ws/metrics", axum::routing::get(ws::handler))
        // Static files (embedded Vue build)
        .fallback(serve_embedded)
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("dash server listening on http://localhost:{port}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn serve_embedded(uri: axum::http::Uri) -> impl axum::response::IntoResponse {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    match Asset::get(path) {
        Some(content) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            (
                [(axum::http::header::CONTENT_TYPE, mime.as_ref())],
                content.data.into_owned(),
            )
                .into_response()
        }
        None => {
            // SPA fallback — serve index.html for all unmatched routes
            match Asset::get("index.html") {
                Some(content) => (
                    [(axum::http::header::CONTENT_TYPE, "text/html")],
                    content.data.into_owned(),
                )
                    .into_response(),
                None => (
                    axum::http::StatusCode::NOT_FOUND,
                    "Frontend not built. Run: cd web && pnpm build",
                )
                    .into_response(),
            }
        }
    }
}
