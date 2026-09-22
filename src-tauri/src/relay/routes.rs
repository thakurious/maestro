//! HTTP handlers for the mobile relay. Every handler is a thin translation
//! layer: pull `AppState` off the shared `AppHandle`, call the exact same
//! function the matching Tauri command calls, serialize the result. No
//! business logic lives here — see `relay/mod.rs`'s module doc.

use crate::models::{Project, Worktree};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use tauri::Manager;

use super::auth::{AccessLevel, DeviceAuth};
use super::devices::PairedDevice;
use super::server::RelayCtx;
use super::RelayState;

pub(super) struct ApiError(String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": self.0 })),
        )
            .into_response()
    }
}

impl From<String> for ApiError {
    fn from(value: String) -> Self {
        ApiError(value)
    }
}

/// A worktree's checked-out path, looked up by id — the join point between
/// the frontend's `worktreeId` addressing and the backend
/// (`terminal.rs`) that addresses by root path instead. The `worktrees`
/// table (`db.rs`) already exists for exactly this: a stable id over
/// `git worktree list`'s own reconciled paths.
fn worktree_root_path(
    state: &tauri::State<'_, AppState>,
    worktree_id: &str,
) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    conn.query_row(
        "SELECT path FROM worktrees WHERE id = ?1",
        rusqlite::params![worktree_id],
        |row| row.get(0),
    )
    .map_err(|_| format!("no such worktree '{worktree_id}'"))
}

async fn list_projects(State(ctx): State<RelayCtx>) -> Result<Json<Vec<Project>>, ApiError> {
    let state = ctx.app.state::<AppState>();
    let projects = crate::commands::projects::list_projects(state)
        .await
        .map_err(ApiError)?;
    Ok(Json(projects))
}

async fn list_worktrees(
    State(ctx): State<RelayCtx>,
    Path(project_id): Path<String>,
) -> Result<Json<Vec<Worktree>>, ApiError> {
    let state = ctx.app.state::<AppState>();
    let worktrees = crate::commands::worktrees::list_worktrees(state, project_id)
        .await
        .map_err(ApiError)?;
    Ok(Json(worktrees))
}

/// Terminal sessions live in a worktree — editor/diff/etc. tabs are
/// desktop-chrome-only and out of scope (see the plan doc). Terminal rows
/// populate `ManagedProcess.worktree_root` (`processes.rs`), so filtering
/// on the resolved root covers them.
async fn list_sessions(
    State(ctx): State<RelayCtx>,
    Path(worktree_id): Path<String>,
) -> Result<Json<Vec<crate::processes::SessionRow>>, ApiError> {
    let state = ctx.app.state::<AppState>();
    let root = worktree_root_path(&state, &worktree_id).map_err(ApiError)?;
    let sessions = crate::processes::session_rows(&state)
        .map_err(ApiError)?
        .into_iter()
        .filter(|row| row.worktree_root.as_deref() == Some(root.as_str()))
        .collect();
    Ok(Json(sessions))
}

/// Every terminal session across every worktree, not just one.
///
/// Now the *reconcile* path — `/api/sessions/stream` is what keeps the
/// list live. Reads `AppState` directly rather than going through
/// `list_managed_processes`, whose `sysinfo` refresh made every paired
/// device's poll re-sample the desktop's entire process table for metrics
/// no session list displays.
async fn list_all_sessions(
    State(ctx): State<RelayCtx>,
) -> Result<Json<Vec<crate::processes::SessionRow>>, ApiError> {
    let state = ctx.app.state::<AppState>();
    Ok(Json(
        crate::processes::session_rows(&state).map_err(ApiError)?,
    ))
}

/// Backs the mobile "Add context" file picker — the same
/// gitignore-respecting `git ls-files` enumeration the desktop's own
/// @-mention search uses.
async fn worktree_files(
    State(ctx): State<RelayCtx>,
    Path(worktree_id): Path<String>,
) -> Result<Json<Vec<String>>, ApiError> {
    let state = ctx.app.state::<AppState>();
    let root = worktree_root_path(&state, &worktree_id).map_err(ApiError)?;
    let files = crate::search::list_files(std::path::Path::new(&root))
        .await
        .map_err(ApiError)?;
    Ok(Json(files))
}

#[derive(serde::Deserialize)]
struct WriteTerminalBody {
    data: String,
}

async fn write_terminal(
    State(ctx): State<RelayCtx>,
    Path(terminal_id): Path<String>,
    Json(body): Json<WriteTerminalBody>,
) -> Result<StatusCode, ApiError> {
    let state = ctx.app.state::<AppState>();
    crate::terminal::write_terminal(state, terminal_id, body.data)
        .await
        .map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Deserialize)]
struct ResizeTerminalBody {
    rows: u16,
    cols: u16,
}

async fn resize_terminal(
    State(ctx): State<RelayCtx>,
    Path(terminal_id): Path<String>,
    Json(body): Json<ResizeTerminalBody>,
) -> Result<StatusCode, ApiError> {
    let state = ctx.app.state::<AppState>();
    crate::terminal::resize_terminal(state, terminal_id, body.rows, body.cols)
        .await
        .map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn kill_terminal(
    State(ctx): State<RelayCtx>,
    Path(terminal_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let state = ctx.app.state::<AppState>();
    crate::terminal::kill_terminal(ctx.app.clone(), state, terminal_id)
        .await
        .map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Serialize)]
struct ScrollbackResponse {
    text: String,
}

/// Backscroll for a terminal opened cold — otherwise the WS stream only
/// carries output produced *after* the phone connects, and a long-running
/// dev-server terminal would look empty until something new printed.
async fn terminal_scrollback(
    State(ctx): State<RelayCtx>,
    Path(terminal_id): Path<String>,
) -> Result<Json<ScrollbackResponse>, ApiError> {
    let state = ctx.app.state::<AppState>();
    let terminals = state
        .terminals
        .lock()
        .map_err(|e| ApiError(e.to_string()))?;
    let text = terminals
        .get(&terminal_id)
        .map(|handle| handle.tail(crate::terminal::SCROLLBACK_CAP_BYTES))
        .unwrap_or_default();
    Ok(Json(ScrollbackResponse { text }))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct WhoAmI {
    device_id: String,
    access_level: &'static str,
}

/// Lets the mobile client learn its own access level up front (on connect,
/// and again after every reconnect) rather than discovering "read-only"
/// only when a write action 403s — the plan's read-only banner needs to
/// show immediately, not after a failed first attempt.
async fn whoami(Extension(auth): Extension<DeviceAuth>) -> Json<WhoAmI> {
    Json(WhoAmI {
        device_id: auth.device_id,
        access_level: match auth.access {
            AccessLevel::Write => "write",
            AccessLevel::Read => "read",
        },
    })
}

/// Mobile's self-service mirror of the desktop "Connected Devices" pane
/// (see `relay/devices.rs`'s doc comment) — same underlying functions, a
/// second front door onto them rather than a reimplementation. Deliberately
/// thinner than the desktop pane: listing and revoking cover "who's
/// connected, kick one out" from a phone; renaming and access-level changes
/// stay desktop-only, which is an acceptable v1 gap rather than a real
/// requirement gap.
async fn list_devices(State(ctx): State<RelayCtx>) -> Result<Json<Vec<PairedDevice>>, ApiError> {
    let state = ctx.app.state::<AppState>();
    let relay = ctx.app.state::<RelayState>();
    let devices = super::devices::list_paired_devices(state, relay)
        .await
        .map_err(ApiError)?;
    Ok(Json(devices))
}

async fn revoke_device(
    State(ctx): State<RelayCtx>,
    Path(device_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let state = ctx.app.state::<AppState>();
    super::devices::revoke_device(state, device_id)
        .await
        .map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) fn router(ctx: RelayCtx) -> Router {
    let read = axum::middleware::from_fn_with_state(ctx.clone(), super::auth::require_read);
    let write = axum::middleware::from_fn_with_state(ctx.clone(), super::auth::require_write);
    Router::new()
        .route("/api/me", get(whoami).route_layer(read.clone()))
        .route("/api/devices", get(list_devices).route_layer(read.clone()))
        .route(
            "/api/devices/{device_id}/revoke",
            post(revoke_device).route_layer(write.clone()),
        )
        .route(
            "/api/projects",
            get(list_projects).route_layer(read.clone()),
        )
        .route(
            "/api/projects/{project_id}/worktrees",
            get(list_worktrees).route_layer(read.clone()),
        )
        .route(
            "/api/worktrees/{worktree_id}/sessions",
            get(list_sessions).route_layer(read.clone()),
        )
        .route(
            "/api/sessions",
            get(list_all_sessions).route_layer(read.clone()),
        )
        .route(
            "/api/worktrees/{worktree_id}/files",
            get(worktree_files).route_layer(read.clone()),
        )
        .route(
            "/api/terminals/{terminal_id}/scrollback",
            get(terminal_scrollback).route_layer(read.clone()),
        )
        .route(
            "/api/terminals/{terminal_id}/write",
            post(write_terminal).route_layer(write.clone()),
        )
        .route(
            "/api/terminals/{terminal_id}/resize",
            post(resize_terminal).route_layer(write.clone()),
        )
        .route(
            "/api/terminals/{terminal_id}/kill",
            post(kill_terminal).route_layer(write),
        )
        .with_state(ctx)
}
