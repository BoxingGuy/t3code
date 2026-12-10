import { useGT } from "gt-react";
import { memo } from "react";

/**
 * Thin bar along the bottom of the thread header while the agent or its background tasks run.
 * Indeterminate: agents report no completion fraction, so it shows activity, not a percent.
 */
export const HeaderTaskProgressBar = memo(function HeaderTaskProgressBar({
  active,
  pendingTasks,
}: {
  active: boolean;
  pendingTasks: number;
}) {
  const gt = useGT();
  if (!active && pendingTasks === 0) return null;
  const label =
    pendingTasks > 0
      ? gt`Working: ${{ count: pendingTasks }} background task(s) still running`
      : gt`Working`;
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-busy="true"
      className="pointer-events-none absolute inset-x-0 bottom-0 h-0.5 overflow-hidden bg-primary/15"
    >
      <div className="coder-task-progress h-full w-1/3 rounded-full bg-primary motion-reduce:w-full motion-reduce:opacity-60" />
    </div>
  );
});
