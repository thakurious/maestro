import { BookOpenText, WarningCircle } from "@phosphor-icons/react";
import styles from "./SettingsModal.module.css";

/** Daybook used to run scheduled agent turns through the built-in provider
 * adapters. Those adapters are gone — agents now run as ordinary CLI
 * harnesses inside a terminal tab, which Maestro can't schedule on the
 * user's behalf. The pane stays discoverable so the feature isn't a
 * mystery, but every control is disabled until it's rebuilt on top of the
 * harness model. */
export function DaybookPane() {
  return (
    <div className={styles.group}>
      <span className={styles.groupLabel}>Daybook</span>
      <div className={styles.presetRow}>
        <div className={styles.presetText}>
          <div className={styles.presetTitle}>
            <WarningCircle size={14} style={{ verticalAlign: "-2px", marginRight: "0.35rem" }} />
            Temporarily unavailable
          </div>
          <div className={styles.presetDescription}>
            Daybook scheduled agent turns through Maestro's built-in provider wrappers, which have
            been removed. Run agents directly by opening a harness from the <strong>+</strong> menu
            in a terminal tab. Scheduled runs will return once Daybook is rebuilt on top of the
            harness model.
          </div>
        </div>
        <BookOpenText size={22} color="var(--text-mute)" />
      </div>
    </div>
  );
}
