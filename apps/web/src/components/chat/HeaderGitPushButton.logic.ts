import type { VcsStatusResult } from "@t3tools/contracts";

export type HeaderPushPlan =
  | {
      readonly kind: "ready";
      readonly action: "push" | "commit_push";
      readonly isDefaultRef: boolean;
    }
  | { readonly kind: "blocked"; readonly reason: HeaderPushBlockedReason };

export type HeaderPushBlockedReason =
  | "loading"
  | "busy"
  | "not-repo"
  | "no-remote"
  | "detached"
  | "behind"
  | "nothing";

type PushStatus = Pick<
  VcsStatusResult,
  | "isRepo"
  | "refName"
  | "hasPrimaryRemote"
  | "hasUpstream"
  | "hasWorkingTreeChanges"
  | "aheadCount"
  | "behindCount"
  | "isDefaultRef"
>;

/**
 * What the header's push button does. Uncommitted work is committed first (the server writes
 * the message), then pushed; otherwise local commits are pushed. Same gates as the Git menu.
 */
export function resolveHeaderPushPlan(
  status: PushStatus | null | undefined,
  isBusy: boolean,
): HeaderPushPlan {
  if (!status) return { kind: "blocked", reason: "loading" };
  if (isBusy) return { kind: "blocked", reason: "busy" };
  if (!status.isRepo) return { kind: "blocked", reason: "not-repo" };
  if (!status.hasPrimaryRemote) return { kind: "blocked", reason: "no-remote" };
  if (status.refName === null) return { kind: "blocked", reason: "detached" };
  if (status.behindCount > 0) return { kind: "blocked", reason: "behind" };
  const { isDefaultRef } = status;
  if (status.hasWorkingTreeChanges) return { kind: "ready", action: "commit_push", isDefaultRef };
  // Same gate as the Git menu: without local commits the server has nothing to send.
  if (status.aheadCount > 0) return { kind: "ready", action: "push", isDefaultRef };
  return { kind: "blocked", reason: "nothing" };
}
