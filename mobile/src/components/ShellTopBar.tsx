import { List, Skull } from "@phosphor-icons/react";
import { relayClient } from "../api/client";
import { useAuthStore } from "../state/authStore";
import { useTabsStore } from "../state/tabsStore";
import { useWorkspaceStore } from "../state/workspaceStore";

export function ShellTopBar() {
  const openSidebar = useWorkspaceStore((s) => s.openSidebar);
  const worktreeLabel = useWorkspaceStore((s) => s.selectedWorktreeLabel);
  const sessions = useTabsStore((s) => s.sessions);
  const activeTabId = useTabsStore((s) => s.activeTabId);
  const activeSession = sessions.find((s) => s.id === activeTabId) ?? null;
  const setActive = useTabsStore((s) => s.setActive);
  const refresh = useTabsStore((s) => s.refresh);
  const canWrite = useAuthStore((s) => s.accessLevel === "write");

  const title = activeSession?.label ?? worktreeLabel ?? "Maestro";
  const subtitle = activeSession ? "Terminal" : worktreeLabel ? "Sessions" : undefined;

  async function handleKill() {
    if (!activeSession) return;
    if (!window.confirm(`Kill "${activeSession.label}"? This stops the terminal.`)) return;
    await relayClient.killTerminal(activeSession.id);
    setActive(null);
    void refresh();
  }

  return (
    <div className="topbar">
      <button
        type="button"
        className="topbar-back sidebar-toggle"
        onClick={openSidebar}
        aria-label="Menu"
      >
        <List size={18} weight="bold" />
      </button>
      <div className="topbar-titles">
        <div className="topbar-title">{title}</div>
        {subtitle && <div className="topbar-subtitle">{subtitle}</div>}
      </div>
      {activeSession?.kind === "terminal" && canWrite && (
        <div className="topbar-actions">
          <button
            type="button"
            className="icon-button"
            aria-label="Kill"
            onClick={() => void handleKill()}
          >
            <Skull size={16} />
          </button>
        </div>
      )}
    </div>
  );
}
