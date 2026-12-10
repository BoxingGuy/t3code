import type { ContextWindowSnapshot } from "@t3tools/client-runtime/state/context-window";
import { useGT, useLocale } from "gt-react";
import { memo } from "react";

import { useFormattingLocale } from "../../i18n/I18nProvider";
import { formatContextWindowTokens } from "../../lib/contextWindow";
import { cn } from "../../lib/utils";
import { Tooltip, TooltipPopup, TooltipTrigger } from "../ui/tooltip";
import { summarizeHeaderTokenUsage } from "./HeaderTokenUsage.logic";

/** Context window meter in the thread header, with a token breakdown on hover. */
export const HeaderTokenUsage = memo(function HeaderTokenUsage({
  usage,
}: {
  usage: ContextWindowSnapshot | null;
}) {
  const gt = useGT();
  const locale = useLocale();
  const formattingLocale = useFormattingLocale();
  if (usage === null) return null;
  const s = summarizeHeaderTokenUsage(usage);
  const short = (value: number | null) => formatContextWindowTokens(value, formattingLocale);
  const full = (value: number) => value.toLocaleString(locale);
  const value =
    s.maxTokens !== null ? `${short(s.usedTokens)} / ${short(s.maxTokens)}` : short(s.usedTokens);
  const compactAt =
    s.autoCompactThreshold !== null && s.maxTokens !== null && s.autoCompactThreshold < s.maxTokens
      ? (s.autoCompactThreshold / s.maxTokens) * 100
      : null;
  const rows: Array<[string, string]> = [];
  if (s.inputTokens !== null) rows.push([gt`Input`, full(s.inputTokens)]);
  if (s.cachedInputTokens !== null) {
    rows.push([
      gt`Cached input`,
      s.cacheHitPercent !== null
        ? gt`${{ tokens: full(s.cachedInputTokens) }} (${{ percent: s.cacheHitPercent }}% hit)`
        : full(s.cachedInputTokens),
    ]);
  }
  if (s.outputTokens !== null) rows.push([gt`Output`, full(s.outputTokens)]);
  if (s.reasoningOutputTokens !== null) rows.push([gt`Reasoning`, full(s.reasoningOutputTokens)]);
  if (s.lastTurnTokens !== null) rows.push([gt`Last turn`, full(s.lastTurnTokens)]);
  if (s.totalProcessedTokens !== null)
    rows.push([gt`Total processed`, full(s.totalProcessedTokens)]);
  if (s.autoCompactThreshold !== null)
    rows.push([gt`Auto-compacts at`, full(s.autoCompactThreshold)]);
  if (s.cost !== null) {
    rows.push([
      gt`Cost`,
      new Intl.NumberFormat(formattingLocale, {
        style: "currency",
        currency: s.cost.currency,
      }).format(s.cost.amount),
    ]);
  }

  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <div
            tabIndex={0}
            role="meter"
            aria-label={gt`Context window`}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={s.usedPercent ?? undefined}
            aria-valuetext={
              s.usedPercent !== null ? gt`${{ used: s.usedPercent }}% used, ${{ value }}` : value
            }
            className="flex shrink-0 cursor-default items-center gap-1.5 rounded-md px-1.5 py-1 text-xs outline-none hover:bg-black/[0.035] focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring dark:hover:bg-white/[0.08] [-webkit-app-region:no-drag]"
          />
        }
      >
        {s.usedPercent !== null ? (
          <span
            aria-hidden
            className="relative hidden h-[4px] w-14 rounded-full bg-muted-foreground/25 sm:block"
          >
            <span
              className={cn(
                "absolute inset-y-0 left-0 rounded-full",
                s.tone === "error"
                  ? "bg-error"
                  : s.tone === "warning"
                    ? "bg-warning"
                    : "bg-foreground/70",
              )}
              style={{ width: `max(${s.usedPercent}%, 4px)` }}
            />
            {compactAt !== null ? (
              <span
                className="absolute -top-[2px] h-[8px] w-px -translate-x-1/2 bg-foreground/60"
                style={{ left: `${compactAt}%` }}
              />
            ) : null}
          </span>
        ) : null}
        <span
          className={cn(
            "font-medium whitespace-nowrap tabular-nums",
            s.tone === "error"
              ? "text-error-foreground"
              : s.tone === "warning"
                ? "text-warning-foreground"
                : "text-muted-foreground",
          )}
        >
          {s.usedPercent !== null ? `${s.usedPercent}%` : value}
        </span>
      </TooltipTrigger>
      <TooltipPopup side="bottom" align="end">
        <div className="flex min-w-48 flex-col gap-1 text-xs">
          <span className="font-medium text-foreground">
            {s.maxTokens !== null
              ? gt`Context: ${{ used: full(s.usedTokens) }} of ${{ max: full(s.maxTokens) }} tokens`
              : gt`Context: ${{ used: full(s.usedTokens) }} tokens`}
          </span>
          {rows.length > 0 ? (
            <dl className="grid grid-cols-[auto_auto] gap-x-4 gap-y-0.5">
              {rows.map(([label, amount]) => (
                <div key={label} className="contents">
                  <dt className="text-muted-foreground">{label}</dt>
                  <dd className="text-end tabular-nums text-foreground">{amount}</dd>
                </div>
              ))}
            </dl>
          ) : null}
        </div>
      </TooltipPopup>
    </Tooltip>
  );
});
