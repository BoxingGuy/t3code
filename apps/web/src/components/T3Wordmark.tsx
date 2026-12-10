import type { SVGProps } from "react";

/** The Coder mark: a `</>` glyph in currentColor. Kept under its old name so every caller updates. */
export function T3Wordmark(props: SVGProps<SVGSVGElement>) {
  return (
    <svg {...props} viewBox="200 268 624 488" xmlns="http://www.w3.org/2000/svg">
      <g
        fill="none"
        stroke="currentColor"
        strokeWidth="84"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        <path d="M392 352 L232 512 L392 672" />
        <path d="M632 352 L792 512 L632 672" />
        <path d="M560 300 L464 724" />
      </g>
    </svg>
  );
}
