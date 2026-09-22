import {
  ArrowsClockwise,
  CircleHalf,
  Code,
  Info,
  WarningCircle,
  XCircle,
} from "@phosphor-icons/react";
import { useUiStore } from "../../state/uiStore";
import { useActiveWorktree } from "../../state/workspaceStore";
import { THEME_LABELS } from "../../design/themes";
import { useLspStore } from "../../state/lspStore";
import {
  problemsForWorktree,
  summarizeProblems,
  useProblemsStore,
} from "../../state/problemsStore";
import { ProcessPopover } from "../processes/ProcessPopover";
import { BranchSwitcher } from "./BranchSwitcher";
import { NotificationPopover } from "./NotificationPopover";
import styles from "./StatusBar.module.css";

// Branch/ahead-behind/changes reflect the real active worktree (Phase 2).
export function StatusBar() {
  const theme = useUiStore((s) => s.theme);
  const activeWorktree = useActiveWorktree();
  const lspRuntimes = useLspStore((state) => state.runtimeByKey);
  const problemsByOwner = useProblemsStore((state) => state.byOwner);
  const problemSummary = summarizeProblems(
    problemsForWorktree(problemsByOwner, activeWorktree?.id),
  );
  const activeLspStates = activeWorktree
    ? Object.entries(lspRuntimes)
        .filter(([key]) => key.startsWith(`${activeWorktree.id}:`))
        .map(([, runtime]) => runtime)
        .filter((runtime) => runtime.status !== "disabled")
    : [];
  const lspState = activeLspStates.some((runtime) => runtime.status === "error")
    ? "error"
    : activeLspStates.some((runtime) => runtime.status === "starting")
      ? "starting"
      : activeLspStates.length > 0
        ? "ready"
        : null;
  const lspDetail = activeLspStates.find((runtime) => runtime.status === "error")?.detail;

  return (
    <div className={styles.bar}>
      {activeWorktree ? (
        <>
          <BranchSwitcher />
          <span className={styles.item}>
            <ArrowsClockwise size={12} />
            {activeWorktree.ahead}↑ {activeWorktree.behind}↓
          </span>
          {activeWorktree.dirty && (
            <span className={styles.item} style={{ color: "var(--yellow)" }}>
              <CircleHalf size={12} />
              {activeWorktree.changedFiles} changes
            </span>
          )}
        </>
      ) : (
        <span className={styles.item}>No worktree selected</span>
      )}

      <div className={styles.spacer} />

      {problemSummary.total > 0 && (
        <span className={styles.item} title={`${problemSummary.total} total problems`}>
          <XCircle size={12} color="var(--red)" /> {problemSummary.error}
          <WarningCircle size={12} color="var(--yellow)" /> {problemSummary.warning}
          <Info size={12} color="var(--accent-2)" /> {problemSummary.info + problemSummary.hint}
        </span>
      )}
      {lspState && (
        <span
          className={styles.item}
          title={lspDetail}
          style={{
            color:
              lspState === "error"
                ? "var(--red)"
                : lspState === "ready"
                  ? "var(--green)"
                  : "var(--yellow)",
          }}
        >
          <Code size={12} /> LSP · {lspState}
        </span>
      )}
      <span>Theme: {THEME_LABELS[theme]}</span>
      <ProcessPopover />
      <NotificationPopover />
    </div>
  );
}
