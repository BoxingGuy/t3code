import type { ContextWindowSnapshot } from "@t3tools/client-runtime/state/context-window";
import { assert, describe, it } from "vite-plus/test";

import { summarizeHeaderTokenUsage } from "./HeaderTokenUsage.logic";

function snapshot(overrides: Partial<ContextWindowSnapshot>): ContextWindowSnapshot {
  return {
    usedTokens: 0,
    totalProcessedTokens: null,
    maxTokens: null,
    inputTokens: null,
    cachedInputTokens: null,
    outputTokens: null,
    reasoningOutputTokens: null,
    lastUsedTokens: null,
    lastInputTokens: null,
    lastCachedInputTokens: null,
    lastOutputTokens: null,
    lastReasoningOutputTokens: null,
    toolUses: null,
    durationMs: null,
    compactsAutomatically: null,
    autoCompactThreshold: null,
    cost: null,
    remainingTokens: null,
    usedPercentage: null,
    remainingPercentage: null,
    updatedAt: "2026-12-09T00:00:00.000Z",
    ...overrides,
  };
}

describe("summarizeHeaderTokenUsage", () => {
  it("has no percent without a known window", () => {
    const s = summarizeHeaderTokenUsage(snapshot({ usedTokens: 500, usedPercentage: 40 }));
    assert.equal(s.usedPercent, null);
    assert.equal(s.tone, null);
    assert.equal(s.maxTokens, null);
  });

  it("clamps percent and sets tone", () => {
    assert.equal(
      summarizeHeaderTokenUsage(snapshot({ maxTokens: 100, usedPercentage: 85 })).tone,
      "warning",
    );
    const over = summarizeHeaderTokenUsage(snapshot({ maxTokens: 100, usedPercentage: 140 }));
    assert.equal(over.usedPercent, 100);
    assert.equal(over.tone, "error");
  });

  it("computes cache hit rate only from known input", () => {
    assert.equal(
      summarizeHeaderTokenUsage(snapshot({ inputTokens: 200, cachedInputTokens: 150 }))
        .cacheHitPercent,
      75,
    );
    assert.equal(
      summarizeHeaderTokenUsage(snapshot({ inputTokens: 0, cachedInputTokens: 0 })).cacheHitPercent,
      null,
    );
    assert.equal(
      summarizeHeaderTokenUsage(snapshot({ cachedInputTokens: 10 })).cacheHitPercent,
      null,
    );
  });

  it("drops a non-positive compaction threshold", () => {
    assert.equal(
      summarizeHeaderTokenUsage(snapshot({ autoCompactThreshold: 0 })).autoCompactThreshold,
      null,
    );
  });
});
