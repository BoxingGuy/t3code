import { assert, describe, it } from "vite-plus/test";

import { resolveHeaderPushPlan } from "./HeaderGitPushButton.logic";

const clean = {
  isRepo: true,
  refName: "feature",
  hasPrimaryRemote: true,
  hasUpstream: true,
  hasWorkingTreeChanges: false,
  aheadCount: 0,
  behindCount: 0,
  isDefaultRef: false,
} as const;

describe("resolveHeaderPushPlan", () => {
  it("waits for status and busy actions", () => {
    assert.deepEqual(resolveHeaderPushPlan(null, false), { kind: "blocked", reason: "loading" });
    assert.deepEqual(resolveHeaderPushPlan({ ...clean, aheadCount: 1 }, true), {
      kind: "blocked",
      reason: "busy",
    });
  });

  it("blocks what the server would reject", () => {
    assert.deepEqual(resolveHeaderPushPlan({ ...clean, isRepo: false }, false), {
      kind: "blocked",
      reason: "not-repo",
    });
    assert.deepEqual(resolveHeaderPushPlan({ ...clean, hasPrimaryRemote: false }, false), {
      kind: "blocked",
      reason: "no-remote",
    });
    assert.deepEqual(resolveHeaderPushPlan({ ...clean, refName: null, aheadCount: 1 }, false), {
      kind: "blocked",
      reason: "detached",
    });
    assert.deepEqual(resolveHeaderPushPlan({ ...clean, behindCount: 2, aheadCount: 1 }, false), {
      kind: "blocked",
      reason: "behind",
    });
    assert.deepEqual(resolveHeaderPushPlan(clean, false), { kind: "blocked", reason: "nothing" });
  });

  it("commits first when the working tree has changes", () => {
    assert.deepEqual(resolveHeaderPushPlan({ ...clean, hasWorkingTreeChanges: true }, false), {
      kind: "ready",
      action: "commit_push",
      isDefaultRef: false,
    });
  });

  it("pushes local commits and flags the default ref", () => {
    assert.deepEqual(
      resolveHeaderPushPlan({ ...clean, aheadCount: 3, isDefaultRef: true }, false),
      {
        kind: "ready",
        action: "push",
        isDefaultRef: true,
      },
    );
  });
});
