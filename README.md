# Maestro

A cross-platform (Linux-first) Tauri (Rust + React) desktop app that runs
coding-agent CLIs — oh-my-pi, opencode, Claude Code, and Cursor Agent — as
ordinary terminal tabs, inside a VS Code-grade development environment
organized around git projects and worktrees.

Inspired by [Conductor](https://conductor.build), built around your own
design system and theming.

## Status

**Released and in active use — currently v0.13.0** (see the
[releases page](https://github.com/thakurious/maestro/releases)). Builds are
published for Linux (AppImage), macOS (Apple Silicon and Intel), and Windows.
Linux is the primary, best-tested target.

What works today:

- **Projects & worktrees**: add local git repos, create and remove
  `git worktree`s, configurable worktree location, per-project post-create hooks.
- **Agent tabs**: each tab runs an agent harness in a real terminal, so every
  CLI keeps its own config, auth, models, and UI. (Through v0.11 Maestro wrapped
  each agent with its own protocol adapter and chat UI; v0.12 replaced that with
  plain terminals.)
- **Terminal**: WebGL renderer, search, clickable links, scrollback that
  persists across restarts.
- **Editor**: Monaco with LSP support, vim mode, inline git blame, hunk-level
  staging, format on save, Markdown and HTML preview, Excalidraw notes tabs.
- **Git / SCM**: status, diff, branch switching, commit history.
- **Remote control**: a mobile web client paired by QR code over a relay
  (terminal-only).
- OS desktop notifications with a notification history.

Known gaps:

- **Daybook** (an automatic daily work record) is disabled pending a rework for
  the terminal-based harnesses; only its settings pane remains.
- Codex CLI is no longer a first-class integration; it can still be run as a
  terminal like any other command.
- No license has been chosen yet (all rights reserved for now).

## Documentation

The design documents were written before and during the build. Where they
disagree with the code or this README, the code wins.

- [`docs/VERSIONING.md`](./docs/VERSIONING.md) — how releases are cut and published. Current.
- [`docs/V1_SCOPE.md`](./docs/V1_SCOPE.md), [`docs/ROADMAP.md`](./docs/ROADMAP.md),
  [`docs/CHECKLIST.md`](./docs/CHECKLIST.md) — original v1 scope and build plan.
  Largely delivered; the checklist is not kept up to date.
- [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) — tech stack and process
  model (still accurate). Its per-agent protocol sections describe the adapter
  design that v0.12 removed.
- [`docs/OPENCODE_INTEGRATION.md`](./docs/OPENCODE_INTEGRATION.md),
  [`docs/DAYBOOK_FEATURE_PLAN.md`](./docs/DAYBOOK_FEATURE_PLAN.md) — plans for
  the adapter-based opencode integration and Daybook. Both backends were removed
  in v0.12; kept as design history.
- [`docs/V2_ROADMAP.md`](./docs/V2_ROADMAP.md), [`docs/LSP_IMPLEMENTATION_PLAN.md`](./docs/LSP_IMPLEMENTATION_PLAN.md),
  [`docs/PERFORMANCE_AUDIT.md`](./docs/PERFORMANCE_AUDIT.md) — later plans and audits.
- [`docs/design/`](./docs/design/) — the baseline visual design system
  (`Maestro IDE.dc.html` + `support.js`): layout, spacing, component shape,
  and the three baseline themes (Maestro Dark, VS Code Dark+, One Dark Pro).

## Core idea

- **Projects & worktrees** (left sidebar): point Maestro at a local git
  repo; create isolated `git worktree`s so multiple agents can work the
  same repo in parallel without colliding.
- **Tab-based center pane**: each tab is an agent harness running in a
  terminal, a plain terminal, an open file, a diff, or a notes board — all
  scoped to whichever worktree is currently active.
- **VS Code-fidelity everything else**: file tree, Monaco-powered editor
  and diff viewer, source control panel, commit history — strictly
  attached to the active worktree/branch.
- **Worktree hooks**: custom shell scripts (with presets) that run after a
  worktree is created — copy env files, install deps, whatever your repo
  needs.

## Development

```bash
pnpm install
pnpm tauri dev      # run the desktop app
pnpm test           # frontend tests
pnpm lint && pnpm typecheck
```

Requires Node >= 22, pnpm, and a Rust toolchain.

## License

TBD.
