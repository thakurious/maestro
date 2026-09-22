import { Code, Cursor, Pi, Sparkle } from "@phosphor-icons/react";
import type { Icon } from "@phosphor-icons/react";

/** Terminal-native agent harnesses Maestro can launch. Unlike the old
 * provider adapters, Maestro does not talk to these programs at all — it
 * just runs the CLI in a real PTY terminal tab and lets the harness own its
 * own config, auth, models, and UI. Adding one is a matter of adding an
 * entry here and making sure its binary is on the user's PATH. */
export type HarnessKind = "ohMyPi" | "opencode" | "claudeCode" | "cursorAgent";

export interface Harness {
  kind: HarnessKind;
  /** Shown in the `+` menu and used as the terminal tab title. */
  label: string;
  /** One-line vendor hint under the label. */
  subtitle: string;
  /** Command typed into the login shell to start the harness. */
  command: string;
  color: string;
  Icon: Icon;
}

export const HARNESSES: Harness[] = [
  {
    kind: "ohMyPi",
    label: "oh-my-pi",
    subtitle: "pi · omp",
    command: "omp",
    color: "var(--yellow, var(--accent-2))",
    Icon: Pi,
  },
  {
    kind: "opencode",
    label: "opencode",
    subtitle: "bring your own provider",
    command: "opencode",
    color: "var(--accent-2)",
    Icon: Code,
  },
  {
    kind: "claudeCode",
    label: "Claude Code",
    subtitle: "anthropic · claude",
    command: "claude",
    color: "var(--orange, var(--accent))",
    Icon: Sparkle,
  },
  {
    kind: "cursorAgent",
    label: "Cursor Agent",
    subtitle: "cursor · agent",
    command: "cursor-agent",
    color: "var(--accent-2)",
    Icon: Cursor,
  },
];

export const HARNESS_BY_KIND: Record<HarnessKind, Harness> = Object.fromEntries(
  HARNESSES.map((harness) => [harness.kind, harness]),
) as Record<HarnessKind, Harness>;
