import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import { FolderOpen, NotePencil, Plus, Pulse, TerminalWindow } from "@phosphor-icons/react";
import { useUiStore } from "../../state/uiStore";
import { useTabsStore } from "../../state/tabsStore";
import type { Tab } from "../../state/tabsStore";
import { useActiveWorktree } from "../../state/workspaceStore";
import { useKeybindingsStore } from "../../state/keybindingsStore";
import { formatCombo } from "../../design/keymap";
import { HARNESSES, type Harness } from "../../design/harnesses";
import { openProcessesTab } from "../processes/openProcessesTab";
import { workspaceApi } from "../../api/workspace";
import { Kbd } from "../primitives";
import styles from "./TabStrip.module.css";

/** The `+` at the end of a pane's tab strip. Takes the pane it belongs to
 * so a new tab opens *there* rather than in whichever pane happened to
 * have focus, and so two panes' menus can't be open at once. */
export function NewTabMenu({ paneId }: { paneId: string }) {
  const openPaneId = useUiStore((s) => s.newTabMenuPaneId);
  const setOpenPaneId = useUiStore((s) => s.setNewTabMenuOpen);
  const open = openPaneId === paneId;
  const setOpen = (next: boolean) => setOpenPaneId(next ? paneId : null);
  const openTabInPane = useTabsStore((s) => s.openTabInPane);
  const activeWorktree = useActiveWorktree();
  const terminalCombo = useKeybindingsStore((s) => s.comboFor("terminal.new"));

  /** Harnesses are plain CLI programs, so a harness tab is just a terminal
   * tab whose login shell immediately runs the harness command. Maestro
   * doesn't detect, authenticate, or parse them — the harness does all of
   * that itself inside the terminal. */
  function startHarnessTab(harness: Harness) {
    if (!activeWorktree) return;
    const tab: Tab = {
      id: crypto.randomUUID(),
      type: "terminal",
      title: harness.label,
      worktreeRoot: activeWorktree.path,
      initialCommand: harness.command,
    };
    openTabInPane(tab, paneId);
    setOpen(false);
  }

  function startTerminalTab(cwd?: string) {
    if (!activeWorktree) return;
    const tab: Tab = {
      id: crypto.randomUUID(),
      type: "terminal",
      title: `Terminal — ${activeWorktree.branch}`,
      worktreeRoot: activeWorktree.path,
      initialCwd: cwd,
    };
    openTabInPane(tab, paneId);
    setOpen(false);
  }

  /** Same picker `WorkspaceSidebar.tsx`'s "Add project" uses — a bare
   * native folder dialog with no side effects, so reusing it here doesn't
   * couple this to project-adding semantics. */
  async function startTerminalTabInFolder() {
    const path = await workspaceApi.pickProjectFolder();
    if (path) startTerminalTab(path);
    else setOpen(false);
  }

  function startNotesTab() {
    if (!activeWorktree) return;
    const tab: Tab = {
      id: crypto.randomUUID(),
      type: "notes",
      title: "Notes",
      worktreeId: activeWorktree.id,
      worktreeRoot: activeWorktree.path,
    };
    openTabInPane(tab, paneId);
    setOpen(false);
  }

  return (
    <DropdownMenu.Root open={open} onOpenChange={setOpen}>
      <DropdownMenu.Trigger asChild>
        <button type="button" className={styles.newTabTrigger} aria-label="New tab">
          <Plus size={16} />
        </button>
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content className={`${styles.menu} mo-glass`} align="start" sideOffset={6}>
          <div className={styles.sectionLabel}>Start a harness</div>
          {HARNESSES.map((harness) => (
            <DropdownMenu.Item
              key={harness.kind}
              className={styles.agentItem}
              disabled={!activeWorktree}
              onSelect={() => startHarnessTab(harness)}
            >
              <div
                className={styles.agentIcon}
                style={{ background: "#0a0c11", border: "1px solid var(--border-2)" }}
              >
                <harness.Icon size={16} color={harness.color} />
              </div>
              <div className={styles.agentText}>
                <div className={styles.agentName}>{harness.label}</div>
                <div className={styles.agentSubtitle}>{harness.subtitle}</div>
              </div>
            </DropdownMenu.Item>
          ))}

          <div className={styles.menuDivider} />
          <DropdownMenu.Item
            className={styles.terminalItem}
            disabled={!activeWorktree}
            onSelect={() => startTerminalTab()}
          >
            <TerminalWindow size={17} color="var(--green)" />
            <span style={{ fontSize: "var(--text-sm)" }}>New Terminal</span>
            <div style={{ marginLeft: "auto" }}>
              <Kbd>{formatCombo(terminalCombo)}</Kbd>
            </div>
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className={styles.terminalItem}
            disabled={!activeWorktree}
            onSelect={() => void startTerminalTabInFolder()}
          >
            <FolderOpen size={17} color="var(--green)" />
            <span style={{ fontSize: "var(--text-sm)" }}>New Terminal In Folder…</span>
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className={styles.terminalItem}
            disabled={!activeWorktree}
            onSelect={() => startNotesTab()}
          >
            <NotePencil size={17} color="var(--purple)" />
            <span style={{ fontSize: "var(--text-sm)" }}>Notes canvas</span>
            <span
              style={{ marginLeft: "auto", fontSize: "var(--text-2xs)", color: "var(--text-mute)" }}
            >
              Worktree local
            </span>
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className={styles.terminalItem}
            onSelect={() => {
              openProcessesTab();
              setOpen(false);
            }}
          >
            <Pulse size={17} color="var(--purple)" />
            <span style={{ fontSize: "var(--text-sm)" }}>Process Manager</span>
          </DropdownMenu.Item>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}
