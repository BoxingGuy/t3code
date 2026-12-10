import type { ContextWindowSnapshot } from "@t3tools/client-runtime/state/context-window";

export type TokenUsageTone = "error" | "warning" | null;

export interface HeaderTokenUsageSummary {
  /** Whole percent of the context window used, clamped to 0-100; null without a known window. */
  readonly usedPercent: number | null;
  readonly usedTokens: number;
  readonly maxTokens: number | null;
  readonly tone: TokenUsageTone;
  /** Share of input tokens served from the prompt cache, 0-100; null when input is unknown. */
  readonly cacheHitPercent: number | null;
  readonly inputTokens: number | null;
  readonly cachedInputTokens: number | null;
  readonly outputTokens: number | null;
  readonly reasoningOutputTokens: number | null;
  readonly lastTurnTokens: number | null;
  readonly totalProcessedTokens: number | null;
  readonly autoCompactThreshold: number | null;
  readonly cost: { readonly amount: number; readonly currency: string } | null;
}

function finite(value: number | null | undefined): number | null {
  return typeof value === "number" && Number.isFinite(value) ? value : null;
}

export function summarizeHeaderTokenUsage(usage: ContextWindowSnapshot): HeaderTokenUsageSummary {
  const maxTokens =
    finite(usage.maxTokens) !== null && usage.maxTokens! > 0 ? usage.maxTokens! : null;
  const rawPercent = finite(usage.usedPercentage);
  const usedPercent =
    maxTokens !== null && rawPercent !== null
      ? Math.round(Math.max(0, Math.min(100, rawPercent)))
      : null;
  const inputTokens = finite(usage.inputTokens);
  const cachedInputTokens = finite(usage.cachedInputTokens);
  const cacheHitPercent =
    inputTokens !== null && inputTokens > 0 && cachedInputTokens !== null
      ? Math.round(Math.max(0, Math.min(100, (cachedInputTokens / inputTokens) * 100)))
      : null;
  const threshold = finite(usage.autoCompactThreshold);
  return {
    usedPercent,
    usedTokens: usage.usedTokens,
    maxTokens,
    tone:
      usedPercent === null
        ? null
        : usedPercent >= 90
          ? "error"
          : usedPercent >= 80
            ? "warning"
            : null,
    cacheHitPercent,
    inputTokens,
    cachedInputTokens,
    outputTokens: finite(usage.outputTokens),
    reasoningOutputTokens: finite(usage.reasoningOutputTokens),
    lastTurnTokens: finite(usage.lastUsedTokens),
    totalProcessedTokens: finite(usage.totalProcessedTokens),
    autoCompactThreshold: threshold !== null && threshold > 0 ? threshold : null,
    cost: usage.cost ?? null,
  };
}
