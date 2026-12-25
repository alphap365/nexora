//! Nexora news API — Rust backend on the rsnews engine.
//!
//! Run it with:
//!     cargo run --release
//! from the `backend/` folder, then open http://127.0.0.1:8000
//! Set HOST / PORT to change the bind address (default 127.0.0.1:8000).

mod models;
mod seed;
mod sources;
mod store;

use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;
use serde_json::json;

use models::FeedResponse;
use store::Store;

const REFRESH_SECONDS: u64 = 300;

#[derive(Clone)]
struct AppState {
    store: Arc<Store>,
    static_dir: PathBuf,
}

#[derive(Deserialize)]
struct ArticlesQuery {
    category: Option<String>,
    q: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
}

fn err(status: StatusCode, detail: &str) -> Response {
    (status, Json(json!({ "detail": detail }))).into_response()
}

async fn health(State(state): State<AppState>) -> Json<models::Health> {
    Json(state.store.health())
}

async fn categories(State(state): State<AppState>) -> Json<Vec<models::Category>> {
    Json(state.store.categories())
}

async fn articles(
    State(state): State<AppState>,
    Query(query): Query<ArticlesQuery>,
) -> Response {
    let limit = query.limit.unwrap_or(60);
    let offset = query.offset.unwrap_or(0);
    if !(1..=120).contains(&limit) {
        return err(StatusCode::UNPROCESSABLE_ENTITY, "limit must be between 1 and 120");
    }
    let (items, total, updated_at, live) = state.store.query(
        query.category.as_deref().unwrap_or("top"),
        query.q.as_deref().unwrap_or(""),
        limit,
        offset,
    );
    Json(FeedResponse {
        articles: items,
        total,
        updated_at,
        categories: state.store.categories(),
        live,
    })
    .into_response()
}

async fn article(
    State(state): State<AppState>,
    AxumPath(article_id): AxumPath<String>,
) -> Response {
    match state.store.get(&article_id) {
        Some(article) => Json(article).into_response(),
        None => err(StatusCode::NOT_FOUND, "Article not found"),
    }
}

async fn refresh(State(state): State<AppState>) -> Response {
    let store = state.store.clone();
    tokio::task::spawn_blocking(move || store.refresh());
    (StatusCode::ACCEPTED, Json(json!({ "status": "refreshing" }))).into_response()
}

fn content_type(path: &std::path::Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

async fn serve_file(path: PathBuf) -> Response {
    match tokio::fs::read(&path).await {
        Ok(bytes) => {
            let mut headers = HeaderMap::new();
            headers.insert(header::CONTENT_TYPE, content_type(&path).parse().unwrap());
            (StatusCode::OK, headers, bytes).into_response()
        }
        Err(_) => err(StatusCode::NOT_FOUND, "Not found"),
    }
}

async fn index(State(state): State<AppState>) -> Response {
    serve_file(state.static_dir.join("index.html")).await
}

async fn favicon(State(state): State<AppState>) -> Response {
    serve_file(state.static_dir.join("favicon.svg")).await
}

async fn asset(
    State(state): State<AppState>,
    AxumPath(path): AxumPath<String>,
) -> Response {
    // Static dir is flat (app.js, styles.css, favicon.svg); reject traversal.
    if path.split('/').any(|seg| seg == ".." || seg.is_empty()) {
        return err(StatusCode::NOT_FOUND, "Not found");
    }
    serve_file(state.static_dir.join(path)).await
}

async fn cors(req: axum::http::Request<axum::body::Body>, next: axum::middleware::Next) -> Response {
    if req.method() == axum::http::Method::OPTIONS {
        let mut headers = HeaderMap::new();
        headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*".parse().unwrap());
        headers.insert(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, POST".parse().unwrap());
        headers.insert(header::ACCESS_CONTROL_ALLOW_HEADERS, "*".parse().unwrap());
        return (StatusCode::OK, headers).into_response();
    }
    let mut response = next.run(req).await;
    response.headers_mut().insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*".parse().unwrap());
    response
}

#[tokio::main]
async fn main() {
    let store = Arc::new(Store::default());

    // Initial refresh in the background (seeds are served meanwhile),
    // then every REFRESH_SECONDS — same posture as the Python engine.
    let refresh_store = store.clone();
    tokio::spawn(async move {
        let store = refresh_store.clone();
        tokio::task::spawn_blocking(move || refresh_store.refresh()).await.ok();
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(REFRESH_SECONDS));
        tick.tick().await;
        loop {
            tick.tick().await;
            let store = store.clone();
            tokio::task::spawn_blocking(move || store.refresh()).await.ok();
        }
    });

    let static_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("static");
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/categories", get(categories))
        .route("/api/articles", get(articles))
        .route("/api/articles/{id}", get(article))
        .route("/api/refresh", post(refresh))
        .route("/", get(index))
        .route("/favicon.ico", get(favicon))
        .route("/assets/{*path}", get(asset))
        .layer(axum::middleware::from_fn(cors))
        .with_state(AppState { store, static_dir });

    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "8000".to_string());
    let addr: std::net::SocketAddr = format!("{host}:{port}")
        .parse()
        .expect("HOST/PORT must form a valid socket address");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind listener");
    println!("nexora-backend listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error");
}
