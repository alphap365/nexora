//! Nexora news API — Rust backend on the rsnews engine.
//!
//! Run it with:
//!     cargo run --release
//! from the `backend/` folder, then open http://127.0.0.1:8000
//! Set HOST / PORT to change the bind address (default 127.0.0.1:8000).

use std::path::PathBuf;
use std::sync::Arc;

use nexora_core::models;
use nexora_core::Store;

mod auth;

use auth::{Accounts, AuthError, SyncState};

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;
use serde_json::json;

use nexora_core::models::FeedResponse;

const REFRESH_SECONDS: u64 = 300;

#[derive(Clone)]
struct AppState {
    store: Arc<Store>,
    accounts: Arc<Accounts>,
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

fn auth_err(error: AuthError) -> Response {
    let status = StatusCode::from_u16(error.status()).unwrap_or(StatusCode::UNAUTHORIZED);
    err(status, error.message())
}

fn bearer_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
}

fn require_user(state: &AppState, headers: &HeaderMap) -> Result<String, Response> {
    let token = bearer_token(headers).ok_or_else(|| auth_err(AuthError::Unauthorized))?;
    state
        .accounts
        .username_for_token(&token)
        .ok_or_else(|| auth_err(AuthError::Unauthorized))
}

#[derive(Deserialize)]
struct AuthRequest {
    username: String,
    password: String,
}

async fn register(
    State(state): State<AppState>,
    Json(body): Json<AuthRequest>,
) -> Response {
    match state.accounts.register(&body.username, &body.password) {
        Ok(token) => (
            StatusCode::CREATED,
            Json(json!({ "token": token, "username": body.username.trim() })),
        )
            .into_response(),
        Err(e) => auth_err(e),
    }
}

async fn login(State(state): State<AppState>, Json(body): Json<AuthRequest>) -> Response {
    match state.accounts.login(&body.username, &body.password) {
        Ok(token) => {
            let username = state
                .accounts
                .username_for_token(&token)
                .unwrap_or_else(|| body.username.trim().to_string());
            Json(json!({ "token": token, "username": username })).into_response()
        }
        Err(e) => auth_err(e),
    }
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match require_user(&state, &headers) {
        Ok(username) => Json(json!({
            "username": username,
            "created_at": state.accounts.created_at(&username),
        }))
        .into_response(),
        Err(e) => e,
    }
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match bearer_token(&headers) {
        Some(token) => {
            state.accounts.logout(&token);
            Json(json!({ "status": "ok" })).into_response()
        }
        None => auth_err(AuthError::Unauthorized),
    }
}

async fn sync_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match require_user(&state, &headers) {
        Ok(username) => Json(state.accounts.get_sync(&username)).into_response(),
        Err(e) => e,
    }
}

async fn sync_put(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SyncState>,
) -> Response {
    match require_user(&state, &headers) {
        Ok(username) => {
            state.accounts.put_sync(&username, body);
            Json(state.accounts.get_sync(&username)).into_response()
        }
        Err(e) => e,
    }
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
    // Full-text enrichment (rsnews extraction) is blocking network work.
    let store = state.store.clone();
    let found = tokio::task::spawn_blocking(move || store.get_with_full_text(&article_id))
        .await
        .unwrap_or(None);
    match found {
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
        headers.insert(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, POST, PUT".parse().unwrap());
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

    let accounts_file = std::env::var("NEXORA_DATA_FILE").map(PathBuf::from).unwrap_or_else(|_| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/accounts.json")
    });
    let accounts = Arc::new(Accounts::load(accounts_file));

    let static_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("static");
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/categories", get(categories))
        .route("/api/articles", get(articles))
        .route("/api/articles/{id}", get(article))
        .route("/api/refresh", post(refresh))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/me", get(me))
        .route("/api/auth/logout", post(logout))
        .route("/api/sync", get(sync_get).put(sync_put))
        .route("/", get(index))
        .route("/favicon.ico", get(favicon))
        .route("/assets/{*path}", get(asset))
        .layer(axum::middleware::from_fn(cors))
        .with_state(AppState {
            store,
            accounts,
            static_dir,
        });

    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "8000".to_string());
    let addr: std::net::SocketAddr = format!("{host}:{port}")
        .parse()
        .expect("HOST/PORT must form a valid socket address");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind listener");
    println!("nexora-backend listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error");
}
