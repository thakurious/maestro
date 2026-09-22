/** Wire types for the mobile relay's REST/WS API
 * (`src-tauri/src/relay/*.rs`). Mirrors — deliberately duplicated rather
 * than imported across the package boundary, since `mobile/` is a
 * standalone Vite project with its own `tsconfig.json` — the relay's Rust
 * structs 1:1. Keep in step with both if either changes shape. */

/** Mirrors `models.rs`'s `Project`. */
export interface Project {
  id: string;
  name: string;
  rootPath: string;
  addedAt: string;
}

/** Mirrors `models.rs`'s `Worktree`. */
export interface Worktree {
  id: string;
  projectId: string;
  path: string;
  branch: string;
  isPrimary: boolean;
  isDetached: boolean;
  isLocked: boolean;
  ahead: number;
  behind: number;
  dirty: boolean;
  changedFiles: number;
}

export type ManagedProcessKind = "terminal" | "languageServer" | "hook";
export type ManagedProcessStatus = "running" | "exited";

/** Mirrors `processes.rs`'s `SessionRow` — identity and status, without
 * the CPU/memory metrics the desktop Process Manager shows. Those cost a
 * full `sysinfo` process-table refresh on the desktop and nothing here
 * renders them, so the relay serves this lighter row to both the
 * `/api/sessions` reconcile and the `/api/sessions/stream` push. */
export interface ManagedProcess {
  id: string;
  kind: ManagedProcessKind;
  label: string;
  detail: string | null;
  worktreeId: string | null;
  worktreeRoot: string | null;
  tabId: string | null;
  pid: number | null;
  startedAtMs: number;
  status: ManagedProcessStatus;
}

export interface RelayDevice {
  id: string;
  name: string;
  accessLevel: "write" | "read";
  createdAt: string;
  lastSeenAt: string | null;
  revokedAt: string | null;
  online: boolean;
}

export interface WhoAmI {
  deviceId: string;
  accessLevel: "write" | "read";
}
