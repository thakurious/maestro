use crate::lsp::{LspProcessKey, LspServerEntry, LspServerKind, LspServerStatus};
use crate::terminal::TerminalHandle;
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot::Sender;

/// One in-flight worktree hook run — the cancel signal
/// `cancel_worktree_hook` needs, plus the reporting fields the Process
/// Manager needs. Keyed by worktree id in `AppState::hook_runs`; only one
/// hook runs per worktree at a time.
pub struct HookRunEntry {
    pub cancel_tx: Sender<()>,
    pub pid: Option<u32>,
    pub started_at_ms: u64,
    pub worktree_path: String,
    pub branch: String,
}

/// One in-flight `git clone` — just the cancel signal `cancel_project_clone`
/// needs. Keyed by a client-minted clone id in `AppState::clone_runs`
/// (there's no project/worktree id yet until the clone finishes, so unlike
/// `HookRunEntry` this doesn't carry Process-Manager reporting fields).
pub struct CloneRunEntry {
    pub cancel_tx: Sender<()>,
}

pub struct AppState {
    pub db: Mutex<Connection>,
    /// In-flight hook runs, keyed by worktree id — carrying a one-shot
    /// cancel signal so `cancel_worktree_hook` can stop one without
    /// needing to hand the running `Child` itself across the command
    /// boundary.
    pub hook_runs: Mutex<HashMap<String, HookRunEntry>>,
    /// In-flight `git clone` runs (Add Project → "Clone from GitHub…"),
    /// keyed by a client-minted clone id — see `CloneRunEntry`.
    pub clone_runs: Mutex<HashMap<String, CloneRunEntry>>,
    /// Live file watchers, keyed by worktree id — one per *open* worktree,
    /// not all worktrees at once (see docs/ROADMAP.md Phase 3). Dropping a
    /// worktree's entry stops its watcher.
    pub watchers: Mutex<HashMap<String, crate::watcher::WorktreeWatcher>>,
    /// Server availability probes are independent of live LSP processes.
    /// The transport milestone will add a separate `(worktree, server)` map;
    /// this cache only prevents repeated version subprocesses on UI mounts.
    pub lsp_status_cache: Mutex<HashMap<LspServerKind, LspServerStatus>>,
    /// Live language servers, one per `(worktree, language adapter)`. Child
    /// ownership stays inside each server's Tokio supervisor; this map holds
    /// the bounded control channel and generation used for race-safe cleanup.
    pub lsp_servers: Mutex<HashMap<LspProcessKey, LspServerEntry>>,
    /// Live terminal tabs, keyed by terminal id (== the tab id).
    pub terminals: Mutex<HashMap<String, TerminalHandle>>,
    /// Cooperative cancel flags for in-flight text searches, keyed by
    /// search id — polled between files (see `search.rs::search_in_files`)
    /// rather than a `oneshot::Sender` like the hook-cancel path, since a
    /// search isn't a single child process to kill, just a loop to stop.
    pub search_cancel_flags: Mutex<HashMap<String, Arc<AtomicBool>>>,
}
