import { thrownErrorMessage } from "@t3tools/client-runtime/errors";
import {
  isAtomCommandInterrupted,
  squashAtomCommandFailure,
} from "@t3tools/client-runtime/state/runtime";
import { AuthSourceControlWriteScope, type EnvironmentId, type ThreadId } from "@t3tools/contracts";
import { useGT, useMessages } from "gt-react";
import { ArrowUpFromLineIcon, LoaderCircleIcon } from "lucide-react";
import { memo } from "react";

import { requestConfirmDialog } from "~/confirmDialog";
import { randomUUID } from "~/lib/utils";
import { useEnvironmentQuery } from "~/state/query";
import { readEnvironmentScope, useEnvironmentScope } from "~/state/session";
import { useGitStackedAction, useSourceControlActionRunning } from "~/state/sourceControlActions";
import { vcsEnvironment } from "~/state/vcs";
import { Button } from "../ui/button";
import { SharedTooltipTrigger } from "../ui/shared-tooltip";
import { toastManager } from "../ui/toast";
import { type HeaderPushBlockedReason, resolveHeaderPushPlan } from "./HeaderGitPushButton.logic";

const RUNNING_ACTIONS = ["runStackedAction", "pull", "publishRepository"] as const;

/** One-click push in the thread header. Commits uncommitted work first, then pushes. */
export const HeaderGitPushButton = memo(function HeaderGitPushButton({
  environmentId,
  cwd,
  threadId,
}: {
  environmentId: EnvironmentId;
  cwd: string | null;
  threadId: ThreadId | null;
}) {
  const gt = useGT();
  const m = useMessages();
  const scope = { environmentId, cwd };
  const canWrite = useEnvironmentScope(environmentId, AuthSourceControlWriteScope);
  const { data: status } = useEnvironmentQuery(
    cwd === null ? null : vcsEnvironment.status({ environmentId, input: { cwd } }),
  );
  const isBusy = useSourceControlActionRunning(scope, RUNNING_ACTIONS);
  const stackedAction = useGitStackedAction(scope);

  if (cwd === null || !canWrite || status?.isRepo === false) return null;

  const plan = resolveHeaderPushPlan(status, isBusy);
  const blockedLabel: Record<HeaderPushBlockedReason, string> = {
    loading: gt`Checking Git status...`,
    busy: gt`A Git action is running.`,
    "not-repo": gt`This folder is not a Git repository.`,
    "no-remote": gt`Add an "origin" remote before pushing.`,
    detached: gt`Detached HEAD: check out a branch before pushing.`,
    behind: gt`Branch is behind upstream. Pull first.`,
    nothing: gt`Nothing to push.`,
  };
  const label =
    plan.kind === "blocked"
      ? blockedLabel[plan.reason]
      : plan.action === "commit_push"
        ? gt`Commit & push to ${{ branch: status?.refName ?? "" }}`
        : gt`Push to ${{ branch: status?.refName ?? "" }}`;

  const push = async () => {
    if (
      plan.kind !== "ready" ||
      !readEnvironmentScope(environmentId, AuthSourceControlWriteScope)
    ) {
      return;
    }
    const branch = status?.refName ?? "";
    if (plan.isDefaultRef) {
      // Fails closed: without a confirm host, a push to the default branch does not run.
      const confirmed =
        (await requestConfirmDialog(gt`Push directly to the default branch "${{ branch }}"?`)) ??
        false;
      if (!confirmed) return;
    }
    const result = await stackedAction.run({
      actionId: randomUUID(),
      action: plan.action,
      expectedBranch: branch,
      ...(threadId ? { threadId } : {}),
    });
    if (result._tag === "Failure") {
      if (isAtomCommandInterrupted(result)) return;
      toastManager.add({
        type: "error",
        title: gt`Push failed`,
        description:
          thrownErrorMessage(squashAtomCommandFailure(result), m) ?? gt`An error occurred.`,
      });
      return;
    }
    toastManager.add({
      type: "success",
      title: result.value.toast.title,
      ...(result.value.toast.description ? { description: result.value.toast.description } : {}),
    });
  };

  return (
    <SharedTooltipTrigger
      render={
        <Button
          type="button"
          size="xs"
          variant="ghost"
          aria-label={label}
          data-toolbar-control=""
          className="shrink-0 [-webkit-app-region:no-drag]"
          disabled={plan.kind !== "ready"}
          onClick={() => void push()}
        />
      }
      label={label}
    >
      {isBusy ? (
        <LoaderCircleIcon aria-hidden className="size-3.5 animate-spin" />
      ) : (
        <ArrowUpFromLineIcon aria-hidden className="size-3.5" />
      )}
      <span className="hidden lg:inline">{gt`Push`}</span>
    </SharedTooltipTrigger>
  );
});
